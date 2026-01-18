@echo off
setlocal enabledelayedexpansion

REM Run load tests with Docker Compose
REM Usage: load-test.bat [test-file]
REM Example: load-test.bat quick-test.js
REM Example: load-test.bat scenarios.js

set "SCRIPT_DIR=%~dp0"
set "PROJECT_DIR=%SCRIPT_DIR%.."

cd /d "%PROJECT_DIR%"

set "TEST_FILE=%~1"
if "%TEST_FILE%"=="" set "TEST_FILE=quick-test.js"

echo ===================================================
echo PMP-CMS Load Tests
echo ===================================================

REM Clean up any existing containers
echo Cleaning up existing containers...
docker compose --profile load-tests down -v 2>nul

REM Build and start services
echo Building and starting services...
docker compose --profile load-tests up -d --build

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
    docker compose --profile load-tests down
    exit /b 1
)

echo Waiting for application... ^(!RETRY_COUNT!/%MAX_RETRIES%^)
timeout /t 2 /nobreak >nul
goto wait_loop

:app_ready
echo Application is healthy!
echo.

REM Run k6 tests
echo Running load tests: %TEST_FILE%
echo ===================================================

docker compose --profile load-tests run --rm k6 run "/tests/%TEST_FILE%"

set TEST_EXIT_CODE=%errorlevel%

echo.
echo ===================================================
if %TEST_EXIT_CODE% equ 0 (
    echo Load tests completed successfully!
) else (
    echo Load tests failed ^(exit code: %TEST_EXIT_CODE%^)
)
echo ===================================================

REM Cleanup
echo Cleaning up...
docker compose --profile load-tests down

exit /b %TEST_EXIT_CODE%
