use std::collections::HashMap;
use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Extension, Json,
};
use uuid::Uuid;

use crate::api::dto::{
    parse_job_status, parse_job_type, CreateJobRequest, CurrentUser, JobListParams,
    JobListResponse, JobResponse, JobStatsResponse,
};
use crate::domain::{Job, JobQuery, JobStatus, JobType, Tenant};
use crate::error::{AppError, AppResult};
use crate::job::{
    BackupHandler, ContentSchedulerHandler, JobHandler, JobQueue, RestoreHandler,
    ViewSchedulerHandler,
};
use crate::storage::{QueryParams, StorageResolver};
use crate::AppState;

/// Create a new job
pub async fn create_job(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
    current_user: Option<Extension<CurrentUser>>,
    Json(request): Json<CreateJobRequest>,
) -> AppResult<(StatusCode, Json<JobResponse>)> {
    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let job_type = parse_job_type(&request.job_type)
        .map_err(|e| AppError::Validation(e))?;

    let external_id = request.external_id
        .unwrap_or_else(|| format!("{}-{}", job_type, Uuid::new_v4()));

    let mut job = Job::new(tenant.id, external_id, job_type)
        .with_payload(request.payload)
        .with_priority(request.priority);

    if let Some(max_retries) = request.max_retries {
        job = job.with_max_retries(max_retries);
    }

    if let Some(scheduled_at) = request.scheduled_at {
        job = job.with_scheduled_at(scheduled_at);
    }

    if let Some(Extension(user)) = current_user {
        job = job.with_created_by(user.user_id);
    }

    let queue = JobQueue::new(&state.storage);
    let created_job = queue.enqueue(job).await
        .map_err(|e| AppError::Internal(format!("Failed to create job: {}", e)))?;

    Ok((StatusCode::CREATED, Json(created_job.into())))
}

/// List jobs for a tenant
pub async fn list_jobs(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
    Query(params): Query<JobListParams>,
) -> AppResult<Json<JobListResponse>> {
    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let job_type = params.job_type
        .as_ref()
        .map(|s| parse_job_type(s))
        .transpose()
        .map_err(|e| AppError::Validation(e))?;

    let status = params.status
        .as_ref()
        .map(|s| parse_job_status(s))
        .transpose()
        .map_err(|e| AppError::Validation(e))?;

    let from_date = params.from_date
        .as_ref()
        .and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok().map(|dt| dt.with_timezone(&chrono::Utc)));

    let to_date = params.to_date
        .as_ref()
        .and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok().map(|dt| dt.with_timezone(&chrono::Utc)));

    let page = params.page.unwrap_or(1).max(1);
    let per_page = params.per_page.unwrap_or(20).min(100);
    let offset = (page - 1) * per_page;

    let mut query = JobQuery::for_tenant(tenant.id)
        .with_pagination(per_page, offset);

    if let Some(jt) = job_type {
        query = query.with_job_type(jt);
    }

    if let Some(s) = status {
        query = query.with_status(s);
    }

    if let Some(created_by) = params.created_by {
        query = query.with_created_by(created_by);
    }

    if let (Some(from), Some(to)) = (from_date, to_date) {
        query = query.with_date_range(from, to);
    }

    let queue = JobQueue::new(&state.storage);
    let jobs = queue.list(&query).await
        .map_err(|e| AppError::Internal(format!("Failed to list jobs: {}", e)))?;

    // Get total count (without pagination)
    let total_query = JobQuery::for_tenant(tenant.id);
    let all_jobs = queue.list(&total_query).await
        .map_err(|e| AppError::Internal(format!("Failed to count jobs: {}", e)))?;

    let total = all_jobs.len();
    let total_pages = (total + per_page - 1) / per_page;

    let job_responses: Vec<JobResponse> = jobs.into_iter().map(|j| j.into()).collect();

    Ok(Json(JobListResponse {
        jobs: job_responses,
        total,
        page,
        per_page,
        total_pages,
    }))
}

/// Get job statistics for a tenant
pub async fn get_job_stats(
    State(state): State<Arc<AppState>>,
    Path(tenant_external_id): Path<String>,
) -> AppResult<Json<JobStatsResponse>> {
    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let queue = JobQueue::new(&state.storage);
    let stats = queue.stats(tenant.id).await
        .map_err(|e| AppError::Internal(format!("Failed to get job stats: {}", e)))?;

    Ok(Json(stats.into()))
}

/// Get a single job by ID
pub async fn get_job(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, job_id)): Path<(String, Uuid)>,
) -> AppResult<Json<JobResponse>> {
    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let queue = JobQueue::new(&state.storage);
    let job = queue.get(job_id).await
        .map_err(|e| AppError::Internal(format!("Failed to get job: {}", e)))?
        .ok_or_else(|| AppError::NotFound("Job not found".into()))?;

    // Verify tenant
    if job.tenant_id != tenant.id {
        return Err(AppError::NotFound("Job not found".into()));
    }

    Ok(Json(job.into()))
}

/// Cancel a pending job
pub async fn cancel_job(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, job_id)): Path<(String, Uuid)>,
) -> AppResult<Json<JobResponse>> {
    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let queue = JobQueue::new(&state.storage);

    // Verify job exists and belongs to tenant
    let job = queue.get(job_id).await
        .map_err(|e| AppError::Internal(format!("Failed to get job: {}", e)))?
        .ok_or_else(|| AppError::NotFound("Job not found".into()))?;

    if job.tenant_id != tenant.id {
        return Err(AppError::NotFound("Job not found".into()));
    }

    if job.status != JobStatus::Pending {
        return Err(AppError::Validation(format!(
            "Cannot cancel job with status: {}",
            job.status
        )));
    }

    let cancelled_job = queue.cancel(job_id).await
        .map_err(|e| AppError::Internal(format!("Failed to cancel job: {}", e)))?;

    Ok(Json(cancelled_job.into()))
}

/// Retry a failed job
pub async fn retry_job(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, job_id)): Path<(String, Uuid)>,
) -> AppResult<Json<JobResponse>> {
    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let queue = JobQueue::new(&state.storage);

    // Verify job exists and belongs to tenant
    let job = queue.get(job_id).await
        .map_err(|e| AppError::Internal(format!("Failed to get job: {}", e)))?
        .ok_or_else(|| AppError::NotFound("Job not found".into()))?;

    if job.tenant_id != tenant.id {
        return Err(AppError::NotFound("Job not found".into()));
    }

    if job.status != JobStatus::Failed {
        return Err(AppError::Validation(format!(
            "Cannot retry job with status: {}",
            job.status
        )));
    }

    if !job.can_retry() {
        return Err(AppError::Validation("Job has exceeded max retries".into()));
    }

    let retried_job = queue.retry(job_id).await
        .map_err(|e| AppError::Internal(format!("Failed to retry job: {}", e)))?;

    Ok(Json(retried_job.into()))
}

/// Force execute a job immediately
pub async fn execute_job(
    State(state): State<Arc<AppState>>,
    Path((tenant_external_id, job_id)): Path<(String, Uuid)>,
) -> AppResult<Json<JobResponse>> {
    let tenant = find_tenant(&state, &tenant_external_id).await?;

    let queue = JobQueue::new(&state.storage);

    // Get the job
    let job = queue.get(job_id).await
        .map_err(|e| AppError::Internal(format!("Failed to get job: {}", e)))?
        .ok_or_else(|| AppError::NotFound("Job not found".into()))?;

    // Verify tenant
    if job.tenant_id != tenant.id {
        return Err(AppError::NotFound("Job not found".into()));
    }

    // Only pending jobs can be executed
    if job.status != JobStatus::Pending {
        return Err(AppError::Validation(format!(
            "Cannot execute job with status: {}. Only pending jobs can be executed.",
            job.status
        )));
    }

    // Build handlers map
    let handlers = build_handlers(&state.storage);

    // Find the handler for this job type
    let job_type_key = job.job_type.to_string();
    let handler = handlers.get(&job_type_key)
        .ok_or_else(|| AppError::Validation(format!(
            "No handler registered for job type: {}",
            job_type_key
        )))?;

    // Mark job as started
    let running_job = queue.mark_started(job_id).await
        .map_err(|e| AppError::Internal(format!("Failed to mark job as started: {}", e)))?;

    // Execute the job
    match handler.execute(&running_job).await {
        Ok(result) => {
            let completed_job = queue.mark_completed(job_id, result).await
                .map_err(|e| AppError::Internal(format!("Failed to mark job as completed: {}", e)))?;
            Ok(Json(completed_job.into()))
        }
        Err(e) => {
            let failed_job = queue.mark_failed(job_id, &e).await
                .map_err(|mark_err| AppError::Internal(format!(
                    "Job failed: {}. Also failed to mark as failed: {}",
                    e, mark_err
                )))?;
            Ok(Json(failed_job.into()))
        }
    }
}

/// Build the handlers map for job execution
fn build_handlers(storage: &StorageResolver) -> HashMap<String, Arc<dyn JobHandler>> {
    let mut handlers: HashMap<String, Arc<dyn JobHandler>> = HashMap::new();
    let registry = storage.registry().clone();

    // Register backup handler
    let backup_handler = BackupHandler::new(StorageResolver::new(registry.clone()));
    handlers.insert(JobType::Backup.to_string(), Arc::new(backup_handler));

    // Register restore handler
    let restore_handler = RestoreHandler::new(StorageResolver::new(registry.clone()));
    handlers.insert(JobType::Restore.to_string(), Arc::new(restore_handler));

    // Register content scheduler handler
    let scheduler_handler = ContentSchedulerHandler::new(StorageResolver::new(registry.clone()));
    handlers.insert(JobType::ContentScheduler.to_string(), Arc::new(scheduler_handler));

    // Register view scheduler handler
    let view_scheduler_handler = ViewSchedulerHandler::new(StorageResolver::new(registry));
    handlers.insert(JobType::ViewScheduler.to_string(), Arc::new(view_scheduler_handler));

    handlers
}

/// Find tenant by external_id
async fn find_tenant(state: &AppState, external_id: &str) -> AppResult<Tenant> {
    let storage = state.storage.default_storage()?;
    let tenant_values = storage.list(Tenant::collection_name(), &QueryParams::default()).await?;

    let tenant: Tenant = tenant_values
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .find(|t: &Tenant| t.external_id == external_id)
        .ok_or_else(|| AppError::NotFound("Tenant not found".into()))?;

    Ok(tenant)
}
