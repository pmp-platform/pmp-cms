# Jobs Tests
# Tests CRUD operations for background jobs and job execution

# Setup: Create a tenant for job tests
POST {{base_url}}/api/v1/tenants
Content-Type: application/json
{
    "name": "Jobs Test Tenant",
    "external_id": "jobs-test-tenant"
}
HTTP 201
[Captures]
tenant_id: jsonpath "$.id"


# ==================== JOB CRUD ====================

# Test: Create a content_scheduler job
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs
Content-Type: application/json
{
    "job_type": "content_scheduler",
    "external_id": "scheduler-job-1",
    "payload": {
        "batch_size": 50
    },
    "priority": 5
}
HTTP 201
[Asserts]
jsonpath "$.external_id" == "scheduler-job-1"
jsonpath "$.job_type" == "content_scheduler"
jsonpath "$.status" == "pending"
jsonpath "$.priority" == 5
jsonpath "$.payload.batch_size" == 50
jsonpath "$.retries" == 0
jsonpath "$.max_retries" == 3
[Captures]
scheduler_job_id: jsonpath "$.id"


# Test: Create a view_scheduler job
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs
Content-Type: application/json
{
    "job_type": "view_scheduler",
    "payload": {
        "batch_size": 25
    }
}
HTTP 201
[Asserts]
jsonpath "$.job_type" == "view_scheduler"
jsonpath "$.status" == "pending"
[Captures]
view_scheduler_job_id: jsonpath "$.id"


# Test: Create a job with scheduled execution time
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs
Content-Type: application/json
{
    "job_type": "content_scheduler",
    "external_id": "scheduled-job",
    "scheduled_at": "2030-01-01T00:00:00Z",
    "priority": 10
}
HTTP 201
[Asserts]
jsonpath "$.external_id" == "scheduled-job"
jsonpath "$.scheduled_at" != null
jsonpath "$.priority" == 10
[Captures]
scheduled_job_id: jsonpath "$.id"


# Test: Create a job with custom max_retries
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs
Content-Type: application/json
{
    "job_type": "content_scheduler",
    "external_id": "limited-retry-job",
    "max_retries": 1
}
HTTP 201
[Asserts]
jsonpath "$.max_retries" == 1
[Captures]
limited_retry_job_id: jsonpath "$.id"


# ==================== LIST & GET ====================

# Test: List all jobs for tenant
GET {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs
HTTP 200
[Asserts]
jsonpath "$.jobs" count >= 4
jsonpath "$.total" >= 4
jsonpath "$.page" == 1


# Test: List jobs with pagination
GET {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs?page=1&per_page=2
HTTP 200
[Asserts]
jsonpath "$.jobs" count == 2
jsonpath "$.per_page" == 2
jsonpath "$.page" == 1


# Test: List jobs filtered by job_type
GET {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs?job_type=content_scheduler
HTTP 200
[Asserts]
jsonpath "$.jobs[*].job_type" includes "content_scheduler"


# Test: List jobs filtered by status
GET {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs?status=pending
HTTP 200
[Asserts]
jsonpath "$.jobs[*].status" includes "pending"


# Test: Get job stats
GET {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/stats
HTTP 200
[Asserts]
jsonpath "$.total" >= 4
jsonpath "$.pending" >= 4
jsonpath "$.running" >= 0
jsonpath "$.completed" >= 0
jsonpath "$.failed" >= 0
jsonpath "$.cancelled" >= 0


# Test: Get single job
GET {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{scheduler_job_id}}
HTTP 200
[Asserts]
jsonpath "$.id" == "{{scheduler_job_id}}"
jsonpath "$.external_id" == "scheduler-job-1"
jsonpath "$.status" == "pending"


# ==================== JOB CANCEL ====================

# Test: Cancel a pending job
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{scheduled_job_id}}/cancel
HTTP 200
[Asserts]
jsonpath "$.status" == "cancelled"
jsonpath "$.completed_at" != null


# Test: Cannot cancel already cancelled job (validation error)
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{scheduled_job_id}}/cancel
HTTP 422


# ==================== JOB EXECUTION ====================

# Test: Execute a content_scheduler job immediately
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{scheduler_job_id}}/execute
HTTP 200
[Asserts]
jsonpath "$.status" == "completed"
jsonpath "$.started_at" != null
jsonpath "$.completed_at" != null
jsonpath "$.result" != null
jsonpath "$.result.entities_checked" >= 0


# Test: Cannot execute already completed job
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{scheduler_job_id}}/execute
HTTP 422


# Test: Execute a view_scheduler job
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{view_scheduler_job_id}}/execute
HTTP 200
[Asserts]
jsonpath "$.status" == "completed"
jsonpath "$.result.triggers_checked" >= 0


# Test: Verify job status after execution
GET {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{scheduler_job_id}}
HTTP 200
[Asserts]
jsonpath "$.status" == "completed"
jsonpath "$.result" != null


# ==================== JOB RETRY ====================

# Test: Create a job that will fail (using restore without valid backup_data)
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs
Content-Type: application/json
{
    "job_type": "restore",
    "external_id": "failing-restore-job",
    "payload": {
        "backup_data": "invalid"
    }
}
HTTP 201
[Captures]
failing_job_id: jsonpath "$.id"


# Test: Execute the job (should fail)
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{failing_job_id}}/execute
HTTP 200
[Asserts]
jsonpath "$.status" == "failed"
jsonpath "$.error" != null
jsonpath "$.retries" == 1


# Test: Retry a failed job
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{failing_job_id}}/retry
HTTP 200
[Asserts]
jsonpath "$.status" == "pending"
jsonpath "$.retries" == 1


# Test: Execute after retry (will fail again)
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{failing_job_id}}/execute
HTTP 200
[Asserts]
jsonpath "$.status" == "failed"
jsonpath "$.retries" == 2


# Test: Retry again
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{failing_job_id}}/retry
HTTP 200


# Test: Execute again (will fail, now retries=3 which equals max_retries)
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{failing_job_id}}/execute
HTTP 200
[Asserts]
jsonpath "$.status" == "failed"
jsonpath "$.retries" == 3


# Test: Cannot retry job that exceeded max_retries
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{failing_job_id}}/retry
HTTP 422


# ==================== ERROR CASES ====================

# Test: Get non-existent job (404)
GET {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/00000000-0000-0000-0000-000000000000
HTTP 404


# Test: Cancel non-existent job (404)
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/00000000-0000-0000-0000-000000000000/cancel
HTTP 404


# Test: Execute non-existent job (404)
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/00000000-0000-0000-0000-000000000000/execute
HTTP 404


# Test: Retry non-existent job (404)
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/00000000-0000-0000-0000-000000000000/retry
HTTP 404


# Test: Cannot retry pending job (validation error)
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs
Content-Type: application/json
{
    "job_type": "content_scheduler",
    "external_id": "pending-retry-test"
}
HTTP 201
[Captures]
pending_job_id: jsonpath "$.id"

POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/{{pending_job_id}}/retry
HTTP 422


# Test: Invalid job_type is treated as custom
POST {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs
Content-Type: application/json
{
    "job_type": "unknown_type"
}
HTTP 201
[Asserts]
jsonpath "$.job_type" == "custom:unknown_type"


# ==================== FINAL STATS ====================

# Test: Get final stats
GET {{base_url}}/api/v1/tenants/jobs-test-tenant/jobs/stats
HTTP 200
[Asserts]
jsonpath "$.completed" >= 2
jsonpath "$.failed" >= 1
jsonpath "$.cancelled" >= 1


# ==================== CLEANUP ====================

# Cleanup: Delete tenant
DELETE {{base_url}}/api/v1/tenants/jobs-test-tenant
HTTP 204
