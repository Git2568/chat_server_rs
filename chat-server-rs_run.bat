@echo off
setlocal
set "CARGO=D:\Rust\.cargo\bin\cargo.exe"
if not exist "%CARGO%" (
  echo Cargo not found at %CARGO%
  exit /b 1
)
"%CARGO%" run -p app -- --database-url "postgres://user:pass@localhost:5432/chat_db_test"
endlocal
