$ErrorActionPreference='Stop'
Set-Location "$PSScriptRoot\.."
$env:CARGO_TARGET_DIR=Join-Path $PWD 'target'
cargo check --locked
if($LASTEXITCODE){throw 'check'}
cargo test --locked
if($LASTEXITCODE){throw 'tests'}
cargo clippy --locked --all-targets -- -D warnings
if($LASTEXITCODE){throw 'clippy'}
cargo build --locked --release
if($LASTEXITCODE){throw 'build'}
Copy-Item target/release/CuteCursor.exe ../CuteCursor.exe -Force
