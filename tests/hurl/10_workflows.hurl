# Workflows Tests
# Tests workflow CRUD operations and entity workflow transitions

# Setup: Create tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Workflow Test Tenant",
    "external_id": "wf-test-tenant"
}
HTTP 201


# Setup: Create entity type
POST {{base_url}}/api/v1/tenants/wf-test-tenant/entity-types
Content-Type: application/json
{
    "name": "Article",
    "external_id": "article",
    "schema": {
        "type": "object",
        "properties": {
            "title": { "type": "string" },
            "content": { "type": "string" }
        },
        "required": ["title"]
    }
}
HTTP 201
[Captures]
article_type_id: jsonpath "$.id"


# Test: Create a workflow with steps and transitions
POST {{base_url}}/api/v1/tenants/wf-test-tenant/workflows
Content-Type: application/json
{
    "name": "Publishing Workflow",
    "external_id": "publishing",
    "description": "Content publishing workflow",
    "entity_type_id": "{{article_type_id}}",
    "steps": [
        {
            "id": "11111111-1111-1111-1111-111111111111",
            "name": "Draft",
            "status": "draft",
            "order": 1,
            "is_initial": true,
            "is_final": false
        },
        {
            "id": "22222222-2222-2222-2222-222222222222",
            "name": "Review",
            "status": "pending",
            "order": 2,
            "is_initial": false,
            "is_final": false
        },
        {
            "id": "33333333-3333-3333-3333-333333333333",
            "name": "Published",
            "status": "published",
            "order": 3,
            "is_initial": false,
            "is_final": true
        }
    ],
    "transitions": [
        {
            "id": "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
            "name": "Submit for Review",
            "from_step_id": "11111111-1111-1111-1111-111111111111",
            "to_step_id": "22222222-2222-2222-2222-222222222222"
        },
        {
            "id": "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb",
            "name": "Publish",
            "from_step_id": "22222222-2222-2222-2222-222222222222",
            "to_step_id": "33333333-3333-3333-3333-333333333333"
        },
        {
            "id": "cccccccc-cccc-cccc-cccc-cccccccccccc",
            "name": "Send Back",
            "from_step_id": "22222222-2222-2222-2222-222222222222",
            "to_step_id": "11111111-1111-1111-1111-111111111111"
        }
    ]
}
HTTP 201
[Captures]
workflow_id: jsonpath "$.id"
[Asserts]
jsonpath "$.name" == "Publishing Workflow"
jsonpath "$.steps" count == 3
jsonpath "$.transitions" count == 3


# Test: List workflows
GET {{base_url}}/api/v1/tenants/wf-test-tenant/workflows
HTTP 200
[Asserts]
jsonpath "$.data" count >= 1


# Test: Get workflow by ID
GET {{base_url}}/api/v1/tenants/wf-test-tenant/workflows/{{workflow_id}}
HTTP 200
[Asserts]
jsonpath "$.name" == "Publishing Workflow"
jsonpath "$.transitions" count == 3


# Test: Update workflow name
PUT {{base_url}}/api/v1/tenants/wf-test-tenant/workflows/{{workflow_id}}
Content-Type: application/json
{
    "name": "Content Publishing Workflow"
}
HTTP 200
[Asserts]
jsonpath "$.name" == "Content Publishing Workflow"


# ==================== ENTITY WORKFLOW TRANSITIONS ====================

# Create an entity to test workflow transitions
POST {{base_url}}/api/v1/tenants/wf-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "workflow-article",
    "data": {
        "title": "Test Article",
        "content": "This is a test article for workflow testing"
    },
    "status": "draft"
}
HTTP 201
[Captures]
entity_id: jsonpath "$.id"
[Asserts]
jsonpath "$.status" == "draft"


# Test: Get available transitions for entity (should show "Submit for Review" from draft)
GET {{base_url}}/api/v1/tenants/wf-test-tenant/entities/{{entity_id}}/transitions
HTTP 200
[Asserts]
jsonpath "$.current_step.name" == "Draft"
jsonpath "$.current_step.status" == "draft"
jsonpath "$.available_transitions" count == 1
jsonpath "$.available_transitions[0].transition.name" == "Submit for Review"
jsonpath "$.available_transitions[0].to_step.name" == "Review"


# Test: Execute transition (Submit for Review)
POST {{base_url}}/api/v1/tenants/wf-test-tenant/entities/{{entity_id}}/transition
Content-Type: application/json
{
    "transition_id": "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa",
    "comment": "Submitting article for editorial review"
}
HTTP 200
[Asserts]
jsonpath "$.to_step_id" == "22222222-2222-2222-2222-222222222222"
jsonpath "$.comment" == "Submitting article for editorial review"


# Verify entity status changed to pending
GET {{base_url}}/api/v1/tenants/wf-test-tenant/entities/{{entity_id}}
HTTP 200
[Asserts]
jsonpath "$.status" == "pending"


# Test: Get available transitions (should show "Publish" and "Send Back" from pending)
GET {{base_url}}/api/v1/tenants/wf-test-tenant/entities/{{entity_id}}/transitions
HTTP 200
[Asserts]
jsonpath "$.current_step.name" == "Review"
jsonpath "$.current_step.status" == "pending"
jsonpath "$.available_transitions" count == 2


# Test: Execute transition (Publish)
POST {{base_url}}/api/v1/tenants/wf-test-tenant/entities/{{entity_id}}/transition
Content-Type: application/json
{
    "transition_id": "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb",
    "comment": "Approved and published"
}
HTTP 200
[Asserts]
jsonpath "$.to_step_id" == "33333333-3333-3333-3333-333333333333"


# Verify entity status changed to published
GET {{base_url}}/api/v1/tenants/wf-test-tenant/entities/{{entity_id}}
HTTP 200
[Asserts]
jsonpath "$.status" == "published"


# Test: Get workflow history
GET {{base_url}}/api/v1/tenants/wf-test-tenant/entities/{{entity_id}}/workflow-history
HTTP 200
[Asserts]
jsonpath "$" count == 2
jsonpath "$[0].comment" exists
jsonpath "$[1].comment" exists


# Test: Get available transitions from final state (should be empty or none)
GET {{base_url}}/api/v1/tenants/wf-test-tenant/entities/{{entity_id}}/transitions
HTTP 200
[Asserts]
jsonpath "$.current_step.name" == "Published"
jsonpath "$.current_step.is_final" == true
jsonpath "$.available_transitions" count == 0


# ==================== INVALID TRANSITION TESTS ====================

# Create another entity in draft status
POST {{base_url}}/api/v1/tenants/wf-test-tenant/entities
Content-Type: application/json
{
    "entity_type_id": "{{article_type_id}}",
    "external_id": "invalid-transition-article",
    "data": {
        "title": "Invalid Transition Test",
        "content": "This article tests invalid transitions"
    },
    "status": "draft"
}
HTTP 201
[Captures]
entity2_id: jsonpath "$.id"


# Test: Invalid transition (try to use Publish transition from draft - should fail)
POST {{base_url}}/api/v1/tenants/wf-test-tenant/entities/{{entity2_id}}/transition
Content-Type: application/json
{
    "transition_id": "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb",
    "comment": "Trying to skip review"
}
HTTP 422


# Test: Non-existent transition ID
POST {{base_url}}/api/v1/tenants/wf-test-tenant/entities/{{entity2_id}}/transition
Content-Type: application/json
{
    "transition_id": "99999999-9999-9999-9999-999999999999",
    "comment": "Non-existent transition"
}
HTTP 404


# ==================== CLEANUP ====================

DELETE {{base_url}}/api/v1/tenants/wf-test-tenant/entities/{{entity_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/wf-test-tenant/entities/{{entity2_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/wf-test-tenant/workflows/{{workflow_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/wf-test-tenant/entity-types/{{article_type_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/wf-test-tenant
HTTP 204
