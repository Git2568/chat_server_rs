@echo off
setlocal
set "CARGO=D:\Rust\.cargo\bin\cargo.exe"
if not exist "%CARGO%" (
  echo Cargo not found at %CARGO%
  exit /b 1
)
REM "%CARGO%" clean
"%CARGO%" build -p app
endlocal

pause
