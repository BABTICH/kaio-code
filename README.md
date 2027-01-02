# Kaio Code

Kaio Code is a Windows first, local first desktop harness for installed coding agents. The current workspace is a fresh implementation; the existing website and archived projects keep their original terms.

## Prerequisites

- Node.js 26.4.0 and pnpm 11.10.0
- Rust/Cargo 1.101.0 with the `x86_64-pc-windows-gnu` target
- MSYS2 UCRT64 GNU tools on `PATH`: GCC 16.1.0 and GNU ar 2.46 (`gcc` and `ar`); `.cargo/config.toml` selects them for Windows GNU builds
- The Windows WebView2 runtime for the Tauri desktop

The commands below match the root `package.json`. From the repository root, run `pnpm install` once, then:

```powershell
pnpm dev:daemon     # run the Rust daemon
pnpm dev:desktop    # run the Tauri desktop development app
pnpm build          # build desktop frontend and Rust workspace
pnpm typecheck
pnpm test
pnpm lint:rust
```

The desktop scaffold is currently disconnected from the daemon, so starting it does not yet provide the complete Kaio harness. `pnpm build` builds the frontend and Rust workspace; it does not verify a distributable installer.

## Licensing

The Kaio Code implementation started on January 1, 2027 is licensed under the [MIT License](LICENSE), with copyright held by BABTIX. The existing website and archived work retain their original terms.
