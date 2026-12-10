# Development Guide

[日本語](development.ja.md)

## Environment and Setup

VeyraMC is tested on Windows x64 (`x86_64-pc-windows-msvc`). Install Git, [rustup](https://rustup.rs/), and the **Desktop development with C++** workload in [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/#build-tools-for-visual-studio), including the MSVC x64 tools and Windows SDK. Running the app requires an OpenGL-capable graphics driver. The verification script uses Windows PowerShell.

Run `rustup show` from the repository root to confirm that the toolchain pinned in [rust-toolchain.toml](../rust-toolchain.toml) is active. The first run needs internet access to download Rust, its components, and the locked dependencies. Use the same Cargo project and rustup-managed toolchain in your IDE. [Build and run commands](../README.md#build-and-run)

## Development Tools

| Environment | How to run |
| --- | --- |
| CLI | Run the verification command below from the repository root. |
| CLion | Enable the Rust plugin and open the repository root. Use the shared `Cargo Run` and `Cargo Build` configurations. Run the CLI verification command in the integrated terminal. |
| VS Code | Open the repository root and enable the recommended rust-analyzer extension. Choose `Cargo: Run` or `Cargo: Verify` from `Tasks: Run Task`. |
| GitHub Actions | The Windows x64 [workflow](../.github/workflows/ci.yml) runs the same script for PRs to `main` and pushes to `main`. |

## Verification

```powershell
powershell.exe -NoProfile -File ./tools/verify.ps1
```

[tools/verify.ps1](../tools/verify.ps1) runs Format, Check, Clippy, Test, and Build in order and stops at the first failure. Cargo uses the locked dependency set. The [Cargo alias](../.cargo/config.toml) runs Clippy on all targets and treats warnings as errors. Report any pre-existing failure and its impact with the verification results, including in the PR when using one.

For changes that affect window startup or rendering, follow the [manual verification guidance](architecture.md#verifying-changes). The verification script builds with the development profile. Follow the [release guide](release.md) for distribution builds.
