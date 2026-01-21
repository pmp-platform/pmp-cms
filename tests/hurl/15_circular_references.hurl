# Circular Reference Detection Tests
# Tests that circular references are properly detected and rejected

# Setup: Create tenant
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Circular Ref Test Tenant",
    "external_id": "circ-test-tenant"
}
HTTP 201


# ==================== GROUP HIERARCHY CIRCULAR REFERENCE TESTS ====================

# Create root group
POST {{base_url}}/api/v1/tenants/circ-test-tenant/groups
Content-Type: application/json
{
    "name": "Root Group",
    "external_id": "root-group"
}
HTTP 201
[Captures]
root_group_id: jsonpath "$.id"


# Create child group under root
POST {{base_url}}/api/v1/tenants/circ-test-tenant/groups
Content-Type: application/json
{
    "name": "Child Group",
    "external_id": "child-group",
    "parent_id": "{{root_group_id}}"
}
HTTP 201
[Captures]
child_group_id: jsonpath "$.id"
[Asserts]
jsonpath "$.parent_id" == "{{root_group_id}}"


# Create grandchild group under child
POST {{base_url}}/api/v1/tenants/circ-test-tenant/groups
Content-Type: application/json
{
    "name": "Grandchild Group",
    "external_id": "grandchild-group",
    "parent_id": "{{child_group_id}}"
}
HTTP 201
[Captures]
grandchild_group_id: jsonpath "$.id"


# Test: Attempt to set root group's parent to grandchild (creates cycle)
PUT {{base_url}}/api/v1/tenants/circ-test-tenant/groups/{{root_group_id}}
Content-Type: application/json
{
    "name": "Root Group",
    "parent_id": "{{grandchild_group_id}}"
}
HTTP 422


# Test: Attempt to set root group's parent to child (creates cycle)
PUT {{base_url}}/api/v1/tenants/circ-test-tenant/groups/{{root_group_id}}
Content-Type: application/json
{
    "name": "Root Group",
    "parent_id": "{{child_group_id}}"
}
HTTP 422


# Test: Attempt to set child group's parent to grandchild (creates cycle)
PUT {{base_url}}/api/v1/tenants/circ-test-tenant/groups/{{child_group_id}}
Content-Type: application/json
{
    "name": "Child Group",
    "parent_id": "{{grandchild_group_id}}"
}
HTTP 422


# Test: Attempt to set group as its own parent (self-reference)
PUT {{base_url}}/api/v1/tenants/circ-test-tenant/groups/{{root_group_id}}
Content-Type: application/json
{
    "name": "Root Group",
    "parent_id": "{{root_group_id}}"
}
HTTP 422


# Test: Valid parent change should work (no cycle)
POST {{base_url}}/api/v1/tenants/circ-test-tenant/groups
Content-Type: application/json
{
    "name": "Another Root",
    "external_id": "another-root"
}
HTTP 201
[Captures]
another_root_id: jsonpath "$.id"


# Moving grandchild to another root should work
PUT {{base_url}}/api/v1/tenants/circ-test-tenant/groups/{{grandchild_group_id}}
Content-Type: application/json
{
    "name": "Grandchild Group",
    "parent_id": "{{another_root_id}}"
}
HTTP 200
[Asserts]
jsonpath "$.parent_id" == "{{another_root_id}}"


# ==================== CATEGORY HIERARCHY CIRCULAR REFERENCE TESTS ====================

# Create root category
POST {{base_url}}/api/v1/tenants/circ-test-tenant/categories
Content-Type: application/json
{
    "name": "Root Category",
    "external_id": "root-category"
}
HTTP 201
[Captures]
root_category_id: jsonpath "$.id"


# Create child category under root
POST {{base_url}}/api/v1/tenants/circ-test-tenant/categories
Content-Type: application/json
{
    "name": "Child Category",
    "external_id": "child-category",
    "parent_id": "{{root_category_id}}"
}
HTTP 201
[Captures]
child_category_id: jsonpath "$.id"


# Create grandchild category under child
POST {{base_url}}/api/v1/tenants/circ-test-tenant/categories
Content-Type: application/json
{
    "name": "Grandchild Category",
    "external_id": "grandchild-category",
    "parent_id": "{{child_category_id}}"
}
HTTP 201
[Captures]
grandchild_category_id: jsonpath "$.id"


# Test: Attempt to set root category's parent to grandchild (creates cycle)
PUT {{base_url}}/api/v1/tenants/circ-test-tenant/categories/{{root_category_id}}
Content-Type: application/json
{
    "name": "Root Category",
    "parent_id": "{{grandchild_category_id}}"
}
HTTP 422


# Test: Attempt to set category as its own parent
PUT {{base_url}}/api/v1/tenants/circ-test-tenant/categories/{{child_category_id}}
Content-Type: application/json
{
    "name": "Child Category",
    "parent_id": "{{child_category_id}}"
}
HTTP 422


# ==================== CLEANUP ====================

DELETE {{base_url}}/api/v1/tenants/circ-test-tenant/categories/{{grandchild_category_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/circ-test-tenant/categories/{{child_category_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/circ-test-tenant/categories/{{root_category_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/circ-test-tenant/groups/{{grandchild_group_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/circ-test-tenant/groups/{{child_group_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/circ-test-tenant/groups/{{root_group_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/circ-test-tenant/groups/{{another_root_id}}
HTTP 204

DELETE {{base_url}}/api/v1/tenants/circ-test-tenant
HTTP 204
