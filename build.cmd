@echo off
setlocal EnableExtensions DisableDelayedExpansion
pushd "%~dp0" || exit /b 1
call :preflight
if errorlevel 1 goto fail
set "CARGO_TARGET_DIR=%~dp0target"
if /i "%~1"=="preflight" goto ok
if /i "%~1"=="live" goto live
if /i "%~1"=="test" goto frontend
if "%~1"=="" goto frontend
echo Usage: build.cmd [preflight^|test^|live]
goto fail

:frontend
if not exist "ui\node_modules\.bin\tauri.cmd" (
    call npm --prefix ui ci
    if errorlevel 1 goto fail
)
if /i "%~1"=="test" goto test
call npm --prefix ui run release
if errorlevel 1 goto fail
copy /b /y "target\release\Dahagorae.exe" "Dahagorae.exe" >nul
if errorlevel 1 goto fail
echo Built "%CD%\Dahagorae.exe"
goto ok

:test
cargo fmt --all --check || goto fail
cargo test --workspace --all-targets --locked || goto fail
cargo clippy --workspace --all-targets --locked -- -D warnings || goto fail
call npm --prefix ui run format:check
if errorlevel 1 goto fail
call npm --prefix ui test
if errorlevel 1 goto fail
call npm --prefix ui run build
if errorlevel 1 goto fail
goto ok

:live
cargo run --locked --quiet -p win-adapter --example inspect || goto fail
cargo test --locked -p win-adapter --lib -- --ignored --nocapture || goto fail
cargo run --locked --quiet -p win-adapter --example catalog || goto fail
goto ok

:preflight
rustc --version || exit /b 1
cargo --version || exit /b 1
node -v || exit /b 1
call npm -v
if errorlevel 1 exit /b 1
rustc -vV | findstr /c:"host: x86_64-pc-windows-msvc" >nul
if errorlevel 1 (
    echo Missing Rust x86_64-pc-windows-msvc toolchain.
    exit /b 1
)
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if exist "%VSWHERE%" (
    "%VSWHERE%" -latest -prerelease -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -find "VC\Tools\MSVC\*\bin\Hostx64\x64\link.exe" | findstr /i /e "link.exe"
    if not errorlevel 1 exit /b 0
)
if defined VCToolsInstallDir if exist "%VCToolsInstallDir%bin\Hostx64\x64\link.exe" exit /b 0
where link.exe 2>nul | findstr /i /l "\MSVC\\" >nul
if not errorlevel 1 exit /b 0
echo Missing Visual Studio MSVC x64 linker. Install the C++ desktop workload and Windows SDK.
exit /b 1

:fail
echo Build or validation failed.
popd
exit /b 1

:ok
popd
exit /b 0
