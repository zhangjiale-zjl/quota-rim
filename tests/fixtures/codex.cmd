@echo off
if not "%*"=="app-server --listen stdio://" exit /b 1
node "%~dp0codex.cjs"
