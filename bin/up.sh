#!/bin/bash
# Start docker compose environment
# Usage: ./up.sh [profile]
# Example: ./up.sh test

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_DIR"

PROFILE="${1:-default}"

# First run down to clean up
"$SCRIPT_DIR/down.sh" "$PROFILE"

echo "Starting containers (profile: $PROFILE)..."

if [ "$PROFILE" = "default" ]; then
    docker compose up -d
else
    docker compose --profile "$PROFILE" up -d
fi

echo "Waiting for services to be healthy..."
sleep 3

echo "Services started. Use 'docker compose ps' to check status."
echo ""
echo "Connection strings:"

if [ "$PROFILE" = "default" ] || [ "$PROFILE" = "postgres" ]; then
    echo "  PostgreSQL: postgres://pmp:pmp_secret@localhost:5432/pmp_cms"
fi

if [ "$PROFILE" = "test" ]; then
    echo "  PostgreSQL (dev): postgres://pmp:pmp_secret@localhost:5432/pmp_cms"
    echo "  PostgreSQL (test): postgres://pmp_test:pmp_test_secret@localhost:5433/pmp_cms_test"
fi
