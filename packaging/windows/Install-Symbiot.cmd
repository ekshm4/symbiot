@echo off
setlocal
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File "%~dp0Install-Symbiot.ps1"
if errorlevel 1 (
    echo Symbiot setup failed. See the message above.
    pause
    exit /b 1
)
pause
