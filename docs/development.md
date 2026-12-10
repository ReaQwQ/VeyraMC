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

## Local Vanilla Server Tests

Use a 64-bit Java 21 runtime as the test baseline. Download each release's server JAR into its own new working directory outside the checkout. Use the release notes' server JAR links and compare the files with `downloads.server.sha1` in the version metadata linked from the Mojang manifest. [Java requirements](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-20-5) · [1.21 download](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21) · [1.21.1 download](https://www.minecraft.net/en-us/article/minecraft-java-edition-1-21-1) · [Mojang manifest](https://piston-meta.mojang.com/mc/game/version_manifest_v2.json)

1. Save the JAR as `server.jar` and run `java -Xmx1G -jar server.jar nogui` from that release's directory. The first run generates `eula.txt` and stops. The operator reviews the EULA and sets `eula=true` only if they accept it. [Minecraft EULA](https://www.minecraft.net/en-us/eula)
2. Before restarting, set `server-ip=127.0.0.1` in that directory's `server.properties`. Use port `25565` for 1.21 and `25566` for 1.21.1 by setting `server-port`. Keep query, RCON, and port forwarding disabled. Use `online-mode=false` only for these isolated offline interoperability tests. Use `online-mode=true` for official authentication tests once M1-03 is ready. [Server properties](https://minecraft.wiki/w/Server.properties) · [Authentication and server policy](protocol-compatibility.md#authentication-and-server-policy)
3. Restart with the same command. Check the exact release and the `Done` message in the console. Confirm that `Get-NetTCPConnection -LocalPort <port> -State Listen` shows only the expected IPv4 loopback listener for that server, then use `127.0.0.1:<port>` as the destination. Run each version separately, issue `stop` in the console, and keep the generated world, JAR, settings, and logs outside Git.

For framing tests, generate inputs in code using a synthetic packet ID and repeated payload bytes. Use a reader that returns only one byte per read to split both a multi-byte length prefix and its payload. Use adjacent frames to verify boundaries and truncate the prefix and payload separately to verify EOF handling. Exercise lengths just below, at, and above the configured limit. With the limit set to the wire maximum of `2,097,151` bytes, verify that a frame of that size is accepted and that a length prefix needing a fourth byte is rejected. [Java Edition packet framing](https://minecraft.wiki/w/Java_Edition_protocol/Packets)

Record the VeyraMC commit, server release or synthetic case, Java and OS versions for server runs, authentication mode, configured limits, steps, and expected and observed outcomes. Keep synthetic, local offline, and official online results separate. Use sanitized summaries and keep packet captures and account data out of the repository.
