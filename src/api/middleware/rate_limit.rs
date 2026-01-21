use axum::{
    body::Body,
    http::{Request, StatusCode},
    response::{IntoResponse, Response},
};
use governor::{
    clock::DefaultClock,
    middleware::NoOpMiddleware,
    state::{InMemoryState, NotKeyed},
    Quota, RateLimiter,
};
use std::{num::NonZeroU32, sync::Arc, time::Duration};
use tower::{Layer, Service};

/// Rate limit header names
pub const X_RATELIMIT_LIMIT: &str = "X-RateLimit-Limit";
pub const X_RATELIMIT_REMAINING: &str = "X-RateLimit-Remaining";
pub const X_RATELIMIT_RESET: &str = "X-RateLimit-Reset";

/// Rate limiter configuration
#[derive(Debug, Clone)]
pub struct RateLimitConfig {
    /// Maximum requests per second
    pub requests_per_second: u32,
    /// Burst size (allows temporary spikes)
    pub burst_size: u32,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            requests_per_second: 100,
            burst_size: 50,
        }
    }
}

impl RateLimitConfig {
    pub fn new(requests_per_second: u32, burst_size: u32) -> Self {
        Self {
            requests_per_second,
            burst_size,
        }
    }

    /// Create a stricter rate limit for write operations
    pub fn strict() -> Self {
        Self {
            requests_per_second: 20,
            burst_size: 10,
        }
    }
}

type SharedRateLimiter = Arc<RateLimiter<NotKeyed, InMemoryState, DefaultClock, NoOpMiddleware>>;

/// Rate limiting layer for Axum
#[derive(Clone)]
pub struct RateLimitLayer {
    limiter: SharedRateLimiter,
    config: RateLimitConfig,
}

impl RateLimitLayer {
    pub fn new(config: RateLimitConfig) -> Self {
        let quota = Quota::per_second(NonZeroU32::new(config.requests_per_second).unwrap())
            .allow_burst(NonZeroU32::new(config.burst_size).unwrap());

        let limiter = Arc::new(RateLimiter::direct(quota));

        Self { limiter, config }
    }

    pub fn from_env() -> Self {
        let rps = std::env::var("RATE_LIMIT_RPS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(100);

        let burst = std::env::var("RATE_LIMIT_BURST")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(50);

        Self::new(RateLimitConfig::new(rps, burst))
    }

    /// Create a rate limiter for public API endpoints from environment variables
    pub fn public_from_env() -> Self {
        let rps = std::env::var("PUBLIC_RATE_LIMIT_RPS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(50);

        let burst = std::env::var("PUBLIC_RATE_LIMIT_BURST")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(25);

        Self::new(RateLimitConfig::new(rps, burst))
    }
}

impl<S> Layer<S> for RateLimitLayer {
    type Service = RateLimitService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        RateLimitService {
            inner,
            limiter: self.limiter.clone(),
            config: self.config.clone(),
        }
    }
}

/// Rate limiting service
#[derive(Clone)]
pub struct RateLimitService<S> {
    inner: S,
    limiter: SharedRateLimiter,
    config: RateLimitConfig,
}

impl<S> Service<Request<Body>> for RateLimitService<S>
where
    S: Service<Request<Body>, Response = Response> + Clone + Send + 'static,
    S::Future: Send,
{
    type Response = Response;
    type Error = S::Error;
    type Future = std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<Self::Response, Self::Error>> + Send>,
    >;

    fn poll_ready(
        &mut self,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    fn call(&mut self, req: Request<Body>) -> Self::Future {
        let limiter = self.limiter.clone();
        let config = self.config.clone();
        let mut inner = self.inner.clone();

        Box::pin(async move {
            match limiter.check() {
                Ok(_) => {
                    let mut response = inner.call(req).await?;

                    // Add rate limit headers
                    let headers = response.headers_mut();
                    headers.insert(
                        X_RATELIMIT_LIMIT,
                        config.requests_per_second.to_string().parse().unwrap(),
                    );

                    // Estimate remaining (simplified - real implementation would track this)
                    let remaining = config.burst_size.saturating_sub(1);
                    headers.insert(
                        X_RATELIMIT_REMAINING,
                        remaining.to_string().parse().unwrap(),
                    );

                    // Reset time (1 second from now)
                    let reset_time = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs()
                        + 1;
                    headers.insert(
                        X_RATELIMIT_RESET,
                        reset_time.to_string().parse().unwrap(),
                    );

                    Ok(response)
                }
                Err(_) => {
                    let retry_after = limiter
                        .check()
                        .err()
                        .map(|e| e.wait_time_from(governor::clock::Clock::now(&DefaultClock::default())))
                        .unwrap_or(Duration::from_secs(1));

                    Ok(RateLimitExceeded {
                        retry_after,
                        limit: config.requests_per_second,
                    }
                    .into_response())
                }
            }
        })
    }
}

/// Response returned when rate limit is exceeded
struct RateLimitExceeded {
    retry_after: Duration,
    limit: u32,
}

impl IntoResponse for RateLimitExceeded {
    fn into_response(self) -> Response {
        let retry_secs = self.retry_after.as_secs().max(1);
        let reset_time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            + retry_secs;

        let body = serde_json::json!({
            "error": "Too Many Requests",
            "message": "Rate limit exceeded. Please try again later.",
            "retry_after_seconds": retry_secs
        });

        (
            StatusCode::TOO_MANY_REQUESTS,
            [
                ("Retry-After", retry_secs.to_string()),
                ("Content-Type", "application/json".to_string()),
                (X_RATELIMIT_LIMIT, self.limit.to_string()),
                (X_RATELIMIT_REMAINING, "0".to_string()),
                (X_RATELIMIT_RESET, reset_time.to_string()),
            ],
            body.to_string(),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limit_config_default() {
        let config = RateLimitConfig::default();
        assert_eq!(config.requests_per_second, 100);
        assert_eq!(config.burst_size, 50);
    }

    #[test]
    fn test_rate_limit_config_strict() {
        let config = RateLimitConfig::strict();
        assert_eq!(config.requests_per_second, 20);
        assert_eq!(config.burst_size, 10);
    }
}
