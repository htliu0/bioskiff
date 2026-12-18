@echo off
setlocal
chcp 65001 >nul
cd /d "%~dp0"
set "CARGO_TARGET_DIR=%CD%\target"

echo ==========================================
echo             BioSkiff v0.62
echo ==========================================
echo.
echo Local development server: http://127.0.0.1:18080/
echo Press Ctrl+C to stop the server.
echo.

trunk serve --address 127.0.0.1 --port 18080 --open
if errorlevel 1 (
  echo.
  echo Trunk exited with an error. Check the messages above.
  pause
)
