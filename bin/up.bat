@echo off
REM Start docker compose environment
REM Usage: up.bat [profile]
REM Example: up.bat test

setlocal enabledelayedexpansion

set SCRIPT_DIR=%~dp0
set PROJECT_DIR=%SCRIPT_DIR%..

pushd "%PROJECT_DIR%"

set PROFILE=%1
if "%PROFILE%"=="" set PROFILE=default

REM First run down to clean up
call "%SCRIPT_DIR%down.bat" %PROFILE%

echo Starting containers (profile: %PROFILE%)...

if "%PROFILE%"=="default" (
    docker compose up -d
) else (
    docker compose --profile %PROFILE% up -d
)

echo Waiting for services to be healthy...
timeout /t 3 /nobreak >nul

echo Services started. Use 'docker compose ps' to check status.
echo.
echo Connection strings:

if "%PROFILE%"=="default" (
    echo   PostgreSQL: postgres://pmp:pmp_secret@localhost:5432/pmp_cms
)
if "%PROFILE%"=="postgres" (
    echo   PostgreSQL: postgres://pmp:pmp_secret@localhost:5432/pmp_cms
)
if "%PROFILE%"=="test" (
    echo   PostgreSQL (dev): postgres://pmp:pmp_secret@localhost:5432/pmp_cms
    echo   PostgreSQL (test): postgres://pmp_test:pmp_test_secret@localhost:5433/pmp_cms_test
)

if "%PROFILE%"=="migrate" (
    echo.
    echo Running database migrations...
    docker compose --profile migrate logs -f dbmate
)

if "%PROFILE%"=="seed" (
    echo.
    echo Running database migrations and seeds...
    docker compose --profile seed logs -f dbmate dbmate-seed
    echo.
    echo Seed data loaded. Demo tenant: demo-tenant
    echo Demo users (password: Password123):
    echo   - admin@demo.local (Admin)
    echo   - editor@demo.local (Editor)
    echo   - author@demo.local (Author)
)

popd
