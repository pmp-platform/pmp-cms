#!/bin/bash
# Run integration tests with Docker
# Usage: ./test.sh [test-name]
# Example: ./test.sh postgres_integration

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_DIR"

TEST_NAME="${1:-}"

echo "Starting test environment..."
"$SCRIPT_DIR/up.sh" test

echo "Waiting for PostgreSQL to be ready..."
sleep 5

# Check if postgres-test is ready
MAX_RETRIES=30
RETRY_COUNT=0

while ! docker exec pmp-cms-postgres-test pg_isready -U pmp_test -d pmp_cms_test > /dev/null 2>&1; do
    RETRY_COUNT=$((RETRY_COUNT + 1))

    if [ $RETRY_COUNT -ge $MAX_RETRIES ]; then
        echo "Error: PostgreSQL did not become ready in time"
        exit 1
    fi
    echo "Waiting for PostgreSQL... ($RETRY_COUNT/$MAX_RETRIES)"
    sleep 1
done

echo "PostgreSQL is ready."

# Set environment variables for tests
export DATABASE_URL="postgres://pmp_test:pmp_test_secret@localhost:5433/pmp_cms_test"

echo "Running tests..."

if [ -n "$TEST_NAME" ]; then
    cargo test --test "$TEST_NAME" -- --nocapture
else
    # Run all integration tests
    cargo test --test postgres_integration -- --nocapture
fi

TEST_EXIT_CODE=$?

echo ""
echo "Tests completed with exit code: $TEST_EXIT_CODE"

# Optionally clean up (uncomment to auto-cleanup)
# "$SCRIPT_DIR/down.sh" test

exit $TEST_EXIT_CODE
