@echo off
setlocal
pushd "%~dp0" || exit /b 1
if defined CARGO_HOME set "PATH=%CARGO_HOME%\bin;%PATH%"
if exist "%USERPROFILE%\.cargo\bin\cargo.exe" set "PATH=%PATH%;%USERPROFILE%\.cargo\bin"
if /I "%~1"=="-Prebuilt" goto bundled
where.exe cargo.exe >nul 2>&1
if errorlevel 1 goto bundled
cargo.exe run --release --locked -p observer-preview
goto finish
:bundled
echo Using bundled City Growth release Windows build. Local source edits are not compiled.
"target\city-growth-win64\observer-preview.exe" "..\fantasysim-items\fixtures\observer\v1\terrain.json"
:finish
set "result=%errorlevel%"
popd
if not "%result%"=="0" pause
exit /b %result%
