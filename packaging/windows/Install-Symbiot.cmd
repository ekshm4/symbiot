@echo off
setlocal
set "setupDir=%~dp0"
if "%setupDir:~0,2%"=="\\" (
    echo Copy the Symbiot ZIP to a local Windows folder, extract it there, then open Install-Symbiot.cmd.
    pause
    exit /b 1
)
powershell.exe -NoProfile -ExecutionPolicy RemoteSigned -File "%~dp0Install-Symbiot.ps1"
if errorlevel 1 (
    echo Symbiot setup failed. See the message above.
    pause
    exit /b 1
)
pause
