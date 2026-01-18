#!/bin/bash
# Run load tests with Docker Compose
# Usage: load-test.sh [test-file]
# Example: load-test.sh quick-test.js
# Example: load-test.sh scenarios.js

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_DIR"

TEST_FILE="${1:-quick-test.js}"

echo "==================================================="
echo "PMP-CMS Load Tests"
echo "==================================================="

# Clean up any existing containers
echo "Cleaning up existing containers..."
docker compose --profile load-tests down -v 2>/dev/null

# Build and start services
echo "Building and starting services..."
docker compose --profile load-tests up -d --build

# Wait for the app to be healthy
echo "Waiting for application to be healthy..."
MAX_RETRIES=60
RETRY_COUNT=0

while ! docker exec pmp-cms-app curl -sf http://localhost:3000/api/v1/health > /dev/null 2>&1; do
    RETRY_COUNT=$((RETRY_COUNT + 1))
    if [ $RETRY_COUNT -ge $MAX_RETRIES ]; then
        echo "Error: Application did not become healthy in time"
        echo "Application logs:"
        docker logs pmp-cms-app
        docker compose --profile load-tests down
        exit 1
    fi
    echo "Waiting for application... ($RETRY_COUNT/$MAX_RETRIES)"
    sleep 2
done

echo "Application is healthy!"
echo ""

# Run k6 tests
echo "Running load tests: $TEST_FILE"
echo "==================================================="

docker compose --profile load-tests run --rm k6 run "/tests/$TEST_FILE"

TEST_EXIT_CODE=$?

echo ""
echo "==================================================="
if [ $TEST_EXIT_CODE -eq 0 ]; then
    echo "Load tests completed successfully!"
else
    echo "Load tests failed (exit code: $TEST_EXIT_CODE)"
fi
echo "==================================================="

# Cleanup
echo "Cleaning up..."
docker compose --profile load-tests down

exit $TEST_EXIT_CODE
