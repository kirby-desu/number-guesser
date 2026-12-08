@echo off

:: ---------- vvv Put your argument
set "ARGUMENT="
set "FILE_NAME=number-guesser.exe"

if "%ARGUMENT%"=="" (
    "%FILE_NAME%"
) else (
    "%FILE_NAME%" "%ARGUMENT%"
    pause
)