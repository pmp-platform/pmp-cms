@echo off
setlocal enabledelayedexpansion

REM Run integration tests with Docker Compose
REM Usage: integration-test.bat [test-file]
REM Example: integration-test.bat 01_health.hurl

set "SCRIPT_DIR=%~dp0"
set "PROJECT_DIR=%SCRIPT_DIR%.."

cd /d "%PROJECT_DIR%"

set "TEST_FILE=%~1"

echo ===================================================
echo PMP-CMS Integration Tests
echo ===================================================

REM Clean up any existing containers
echo Cleaning up existing containers...
docker compose --profile integration down -v 2>nul

REM Build and start services
echo Building and starting services...
docker compose --profile integration up -d --build

REM Wait for the app to be healthy
echo Waiting for application to be healthy...
set MAX_RETRIES=60
set RETRY_COUNT=0

:wait_loop
docker exec pmp-cms-app curl -sf http://localhost:3000/api/v1/health >nul 2>&1
if %errorlevel% equ 0 goto app_ready

set /a RETRY_COUNT+=1
if !RETRY_COUNT! geq %MAX_RETRIES% (
    echo Error: Application did not become healthy in time
    echo Application logs:
    docker logs pmp-cms-app
    docker compose --profile integration down
    exit /b 1
)

echo Waiting for application... ^(!RETRY_COUNT!/%MAX_RETRIES%^)
timeout /t 2 /nobreak >nul
goto wait_loop

:app_ready
echo Application is healthy!
echo.

REM Run hurl tests
echo Running hurl tests...
echo ===================================================

if "%TEST_FILE%"=="" (
    REM Run all tests sequentially (--jobs 1) to avoid race conditions
    docker compose --profile integration run --rm hurl --test --jobs 1 --glob "**/*.hurl" --variable "base_url=http://app:3000"
) else (
    REM Run specific test file
    docker compose --profile integration run --rm hurl --test --variable "base_url=http://app:3000" "/tests/%TEST_FILE%"
)

set TEST_EXIT_CODE=%errorlevel%

echo.
echo ===================================================
if %TEST_EXIT_CODE% equ 0 (
    echo All tests passed!
) else (
    echo Some tests failed ^(exit code: %TEST_EXIT_CODE%^)
)
echo ===================================================

REM Cleanup
echo Cleaning up...
docker compose --profile integration down

exit /b %TEST_EXIT_CODE%
