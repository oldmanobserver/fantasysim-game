@echo off
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\Verify.ps1" %*
set "result=%errorlevel%"
pause
exit /b %result%
