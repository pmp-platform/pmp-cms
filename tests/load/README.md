# Load Testing with k6

This directory contains k6 load test scripts for PMP-CMS.

## Prerequisites

Install k6: https://k6.io/docs/get-started/installation/

```bash
# Windows (winget)
winget install k6

# macOS
brew install k6

# Linux
sudo gpg -k
sudo gpg --no-default-keyring --keyring /usr/share/keyrings/k6-archive-keyring.gpg --keyserver hkp://keyserver.ubuntu.com:80 --recv-keys C5AD17C747E3415A3642D57D77C6C491D6AC1D69
echo "deb [signed-by=/usr/share/keyrings/k6-archive-keyring.gpg] https://dl.k6.io/deb stable main" | sudo tee /etc/apt/sources.list.d/k6.list
sudo apt-get update
sudo apt-get install k6
```

## Running Tests

### Start the application

```bash
# Start with PostgreSQL storage
bin/up.sh postgres
cargo run -- -s resources/postgres-storage.yaml serve
```

### Run load tests

```bash
# Run all scenarios
k6 run tests/load/scenarios.js

# Run with custom options
k6 run --vus 50 --duration 2m tests/load/scenarios.js

# Run specific scenario
k6 run --env SCENARIO=entities_crud tests/load/scenarios.js

# Output results to JSON
k6 run --out json=results.json tests/load/scenarios.js
```

## Test Scenarios

| Scenario | Description |
|----------|-------------|
| `health_check` | Basic health endpoint (baseline) |
| `entities_crud` | Create, read, update, delete entities |
| `entities_list` | List entities with pagination |
| `entities_search` | Full-text search queries |
| `auth_flow` | Login, authenticated requests, logout |
| `mixed_workload` | Realistic mix of operations |

## Performance Baselines

| Endpoint | Target p95 | Target RPS |
|----------|-----------|------------|
| GET /health | < 10ms | 1000+ |
| GET /entities | < 100ms | 500+ |
| GET /entities/:id | < 50ms | 500+ |
| POST /entities | < 200ms | 200+ |
| PUT /entities/:id | < 200ms | 200+ |
| DELETE /entities/:id | < 100ms | 200+ |

## Metrics

Key metrics to monitor:
- `http_req_duration`: Response time (p50, p95, p99)
- `http_req_failed`: Error rate
- `http_reqs`: Requests per second
- `iterations`: Completed test iterations
