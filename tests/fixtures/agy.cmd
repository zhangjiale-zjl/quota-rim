@echo off
if "%*"=="login --status" (
  if exist "%~dp0agy-signed-in" exit /b 0
  exit /b 1
)
if "%*"=="login" (
  echo fixture>"%~dp0agy-signed-in"
  exit /b 0
)
if not "%*"=="usage --json" exit /b 1
type "%~dp0agy.json"
