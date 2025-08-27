@echo off
echo Building and running ICNX egui version...

REM Copy the egui Cargo.toml
copy Cargo-egui.toml Cargo.toml.backup
copy Cargo-egui.toml Cargo.toml

REM Build and run
cargo run --manifest-path=Cargo.toml --bin icnx-egui || (
    echo Build failed!
    copy Cargo.toml.backup Cargo.toml
    pause
    exit /b 1
)

REM Restore original Cargo.toml
copy Cargo.toml.backup Cargo.toml
echo Build completed successfully!
