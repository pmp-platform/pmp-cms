#!/bin/bash
# Run integration tests with Docker Compose
# Usage: ./integration-test.sh [test-file]
# Example: ./integration-test.sh 01_health.hurl

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_DIR"

TEST_FILE="${1:-}"

echo "==================================================="
echo "PMP-CMS Integration Tests"
echo "==================================================="

# Clean up any existing containers
echo "Cleaning up existing containers..."
docker compose --profile integration down -v 2>/dev/null || true

# Build and start services
echo "Building and starting services..."
docker compose --profile integration up -d --build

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
        docker compose --profile integration down
        exit 1
    fi

    echo "Waiting for application... ($RETRY_COUNT/$MAX_RETRIES)"
    sleep 2
done

echo "Application is healthy!"

# Run hurl tests
echo ""
echo "Running hurl tests..."
echo "==================================================="

if [ -n "$TEST_FILE" ]; then
    # Run specific test file
    docker compose --profile integration run --rm hurl \
        --test \
        --variable "base_url=http://app:3000" \
        "/tests/$TEST_FILE"
else
    # Run all tests sequentially (--jobs 1) to avoid race conditions
    docker compose --profile integration run --rm hurl \
        --test \
        --jobs 1 \
        --glob "**/*.hurl" \
        --variable "base_url=http://app:3000"
fi

TEST_EXIT_CODE=$?

echo ""
echo "==================================================="
if [ $TEST_EXIT_CODE -eq 0 ]; then
    echo "All tests passed!"
else
    echo "Some tests failed (exit code: $TEST_EXIT_CODE)"
fi
echo "==================================================="

# Cleanup (optional - comment out to keep containers for debugging)
echo "Cleaning up..."
docker compose --profile integration down

exit $TEST_EXIT_CODE
