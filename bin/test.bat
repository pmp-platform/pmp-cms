@echo off
REM Run integration tests with Docker
REM Usage: test.bat [test-name]
REM Example: test.bat postgres_integration

setlocal enabledelayedexpansion

set SCRIPT_DIR=%~dp0
set PROJECT_DIR=%SCRIPT_DIR%..

pushd "%PROJECT_DIR%"

set TEST_NAME=%1

echo Starting test environment...
call "%SCRIPT_DIR%up.bat" test

echo Waiting for PostgreSQL to be ready...
timeout /t 5 /nobreak >nul

REM Check if postgres-test is ready
set MAX_RETRIES=30
set RETRY_COUNT=0

:wait_loop
docker exec pmp-cms-postgres-test pg_isready -U pmp_test -d pmp_cms_test >nul 2>&1
if %ERRORLEVEL% equ 0 goto :postgres_ready

set /a RETRY_COUNT+=1
if %RETRY_COUNT% geq %MAX_RETRIES% (
    echo Error: PostgreSQL did not become ready in time
    popd
    exit /b 1
)
echo Waiting for PostgreSQL... (%RETRY_COUNT%/%MAX_RETRIES%)
timeout /t 1 /nobreak >nul
goto :wait_loop

:postgres_ready
echo PostgreSQL is ready.

REM Set environment variables for tests
set DATABASE_URL=postgres://pmp_test:pmp_test_secret@localhost:5433/pmp_cms_test

echo Running tests...

if "%TEST_NAME%"=="" (
    cargo test --test postgres_integration -- --nocapture
) else (
    cargo test --test %TEST_NAME% -- --nocapture
)

set TEST_EXIT_CODE=%ERRORLEVEL%

echo.
echo Tests completed with exit code: %TEST_EXIT_CODE%

popd

REM Optionally clean up (uncomment to auto-cleanup)
REM call "%SCRIPT_DIR%down.bat" test

exit /b %TEST_EXIT_CODE%
