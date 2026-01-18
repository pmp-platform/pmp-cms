@echo off
REM Destroy docker compose environment
REM Usage: down.bat [profile]
REM Example: down.bat test

setlocal enabledelayedexpansion

set SCRIPT_DIR=%~dp0
set PROJECT_DIR=%SCRIPT_DIR%..

pushd "%PROJECT_DIR%"

set PROFILE=%1
if "%PROFILE%"=="" set PROFILE=default

echo Stopping and removing containers (profile: %PROFILE%)...

if "%PROFILE%"=="default" (
    docker compose down --remove-orphans --volumes 2>nul
    docker compose rm -f 2>nul
) else (
    docker compose --profile %PROFILE% down --remove-orphans --volumes 2>nul
    docker compose --profile %PROFILE% rm -f 2>nul
)

popd

echo Done.
