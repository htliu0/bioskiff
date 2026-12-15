@echo off
chcp 65001 >nul
cd /d "%~dp0"
set "CARGO_TARGET_DIR=%CD%\target"

echo Checking WebAssembly target...
rustup target add wasm32-unknown-unknown

echo.
echo Checking Rust code...
cargo check --target wasm32-unknown-unknown
if errorlevel 1 (
  echo cargo check failed.
  pause
  exit /b 1
)

echo.
echo Building optimized website...
trunk build --release
if errorlevel 1 (
  echo trunk build failed.
  pause
  exit /b 1
)

echo.
echo Build completed. Website files are in the dist folder.
pause
