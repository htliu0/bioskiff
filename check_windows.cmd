@echo off
setlocal
chcp 65001 >nul
cd /d "%~dp0"
set "CARGO_TARGET_DIR=%CD%\target"
echo BioSkiff v0.62 - Checking Rust, tests and website assets
cargo check --target wasm32-unknown-unknown || goto :failed
cargo test || goto :failed
trunk build || goto :failed
if not exist "dist\assets\overview.svg" goto :failed
for %%f in (assets\previews\*.svg) do if not exist "dist\assets\previews\%%~nxf" goto :failed
echo All checks passed.
pause
exit /b 0
:failed
echo Check failed. Please review the first error above.
pause
exit /b 1
