use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct PaginationParams {
    /// Page number (1-indexed)
    pub page: Option<usize>,
    /// Items per page (max 100)
    pub per_page: Option<usize>,
    /// Limit number of items (alias for per_page)
    pub limit: Option<usize>,
    /// Offset for pagination (alternative to page)
    pub offset: Option<usize>,
    /// Field to order by
    pub order_by: Option<String>,
    /// Order descending if true
    pub order_desc: Option<bool>,
}

impl PaginationParams {
    pub fn limit(&self) -> usize {
        // Prefer explicit limit, fall back to per_page, default to 20
        // Ensure limit is at least 1 to prevent division by zero
        self.limit
            .or(self.per_page)
            .unwrap_or(20)
            .min(100)
            .max(1)
    }

    pub fn offset(&self) -> usize {
        // If explicit offset provided, use it
        if let Some(offset) = self.offset {
            return offset;
        }

        // Otherwise calculate from page
        let page = self.page.unwrap_or(1).max(1);
        (page - 1) * self.limit()
    }
}

#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    /// List of items
    pub data: Vec<T>,
    /// Total number of items
    pub total: usize,
    /// Current page number
    pub page: usize,
    /// Items per page
    pub per_page: usize,
    /// Total number of pages
    pub total_pages: usize,
}

impl<T> PaginatedResponse<T> {
    pub fn new(data: Vec<T>, total: usize, page: usize, per_page: usize) -> Self {
        let total_pages = if total == 0 {
            1
        } else {
            (total + per_page - 1) / per_page
        };

        Self {
            data,
            total,
            page,
            per_page,
            total_pages,
        }
    }
}
