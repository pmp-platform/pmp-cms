#!/bin/bash
# Destroy docker compose environment
# Usage: ./down.sh [profile]
# Example: ./down.sh test

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

cd "$PROJECT_DIR"

PROFILE="${1:-default}"

echo "Stopping and removing containers (profile: $PROFILE)..."

if [ "$PROFILE" = "default" ]; then
    docker compose down --remove-orphans --volumes 2>/dev/null || true
    docker compose rm -f 2>/dev/null || true
else
    docker compose --profile "$PROFILE" down --remove-orphans --volumes 2>/dev/null || true
    docker compose --profile "$PROFILE" rm -f 2>/dev/null || true
fi

echo "Done."
