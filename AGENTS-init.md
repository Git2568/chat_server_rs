# Repository Guidelines

## Project Structure & Module Organization
This is a Rust workspace with three crates under `crates/`:
- `crates/app`: main HTTP/WebSocket server application.
- `crates/protocol`: wire protocol types and opcodes.
- `crates/common`: shared utilities and configuration.

Supporting assets live in:
- `tests/`: integration and regression tests.
- `examples/` and `examples.json/`: example generators and JSON fixtures.
- `migrations/`: SQL schema and migrations.
- `docs/`: design and operational notes.
- `scripts/`: local smoke tests and helper scripts.

## Build, Test, and Development Commands
Common local commands (PowerShell or cmd):
- `chat-server-rs_debug_build.bat`: builds the `app` crate in debug mode.
- `chat-server-rs_release_build.bat`: builds the `app` crate in release mode.
- `chat-server-rs_run.bat`: runs the server (`cargo run -p app`).
- `cargo test`: runs all unit and integration tests.
- `powershell -ExecutionPolicy Bypass -File scripts\http_smoke_test.ps1`: calls basic HTTP endpoints on `http://localhost:3000`.

## Coding Style & Naming Conventions
Follow standard Rust conventions:
- Indentation: 4 spaces, Rustfmt defaults.
- Naming: `snake_case` for functions/variables, `PascalCase` for types, `SCREAMING_SNAKE_CASE` for constants.
- Prefer `rustfmt` for formatting and keep module boundaries consistent with `crates/` layout.

## Testing Guidelines
Tests are Rust `#[test]` functions and integration tests under `tests/`.
Use `cargo test` for the full suite. For HTTP sanity checks, run the PowerShell smoke test in `scripts/`.
Example JSON fixtures are in `examples.json/` and are validated in `tests/`.

## Commit & Pull Request Guidelines
There is no commit history yet in this repository, so no established commit message convention. Agree on a format (e.g., Conventional Commits) before the first PR.
Pull requests should include:
- A clear description of the change and affected modules.
- Test evidence (commands run and results).
- Updated docs or examples when protocol or API behavior changes.

## Configuration & Security Notes
Local configuration is expected via `.env`. Do not commit secrets. Database schema changes must include a migration in `migrations/`.
