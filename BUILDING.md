# Building TM GPUI Desktop Template

## Prerequisites

- Rust stable toolchain (`rustup`).
- Visual Studio Build Tools with MSVC C++ toolchain (Windows).
- Windows SDK (Windows).

## Dev Workflow

```powershell
cargo check
cargo run

cargo clippy --all-targets -- -D warnings
cargo test --quiet
```

## Disk Size Optimization

`Cargo.toml` configures minimal debug symbols to avoid multi-gigabyte `target/debug` bloat:

```toml
[profile.dev]
debug = "line-tables-only"

[profile.dev.package."*"]
debug = false
```

Clean build artifacts anytime with:

```powershell
cargo clean
```

## Release Build

```powershell
cargo build --release
```

Output: `target/release/tm-gpui-desktop-template.exe`.
