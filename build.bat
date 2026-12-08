@echo off

set "GAME_DIR=build\win\game"

if not exist %GAME_DIR% (
    mkdir %GAME_DIR%
)

if not exist "%GAME_DIR%\assets" mkdir "%GAME_DIR%\assets"

cargo build --release

:: Executable
copy /Y "target\release\number-guesser.exe" "%GAME_DIR%\" || exit /b 1

:: Script
copy /Y "game_resources\scripts\start_with_argument.bat" "%GAME_DIR%\" || exit /b 1

:: Game Resources
copy /Y "game_resources\assets\rules.tff" "%GAME_DIR%\assets\" || exit /b 1
copy /Y "game_resources\assets\about.tff" "%GAME_DIR%\assets\" || exit /b 1
copy /Y "LICENSE" "%GAME_DIR%\" || exit /b 1

if %ERRORLEVEL% == 1 exit /b 1

echo Build successfully completed!
PAUSE