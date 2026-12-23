@echo off
rem Double-click to repeat only the steps after the engine tests of an earlier
rem run (black-box suite, second references, summary); see run-validation.ps1.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0run-validation.ps1" -AfterTests
echo.
pause
