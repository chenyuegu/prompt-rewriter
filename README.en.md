# Prompt Rewriter

[简体中文](./README.md)

**A global prompt rewriter for Windows.** Press `Ctrl+Alt+E` in any text field to turn a rough draft into a clearer prompt, replaced in place. A single `Ctrl+Z` undoes it.

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![CI](https://github.com/chenyuegu/prompt-rewriter/actions/workflows/ci.yml/badge.svg)](https://github.com/chenyuegu/prompt-rewriter/actions/workflows/ci.yml)
![Platform](https://img.shields.io/badge/platform-Windows%2011-0078D6)

> **Status: in development, no release yet.** The repository currently holds the application skeleton; the rewrite flow is being built step by step along the roadmap below.

## Why

Some text fields offer no "rewrite before sending" hook, and a plugin cannot add one. Prompt Rewriter does not depend on any application's debugging interface or plugin system. It reads and writes the focused text field at the operating-system level.

## Planned capabilities

| Capability | Details |
| --- | --- |
| Global shortcut | `Ctrl+Alt+E` by default, configurable in settings |
| Rewriting | Calls an API provider you configure; supports the Anthropic Messages API and OpenAI-compatible APIs |
| In-place write-back | Clipboard plus one batch of keystrokes (`Ctrl+A` → `Ctrl+V`). The target editor records it as a single history entry: `Ctrl+Z` undoes, `Ctrl+Y` redoes |
| Recheck before writing | If the focus or the text has changed, nothing is written, so your in-progress typing is never overwritten |
| Clipboard protection | The clipboard is snapshotted before the write and restored after verification |
| Guards | Skips terminals, Office documents, password fields and read-only fields by default |
| Resident | Tray icon and start-at-login; the API key lives in Windows Credential Manager |

## Design

```
Ctrl+Alt+E
  → Guards: foreground window · focused element is editable text · no unfinished IME composition
  → Read the draft
  → Ask the provider to rewrite it
  → Recheck focus and text; stop if either changed
  → Snapshot clipboard → stage the rewrite → send Ctrl+A → Ctrl+V in one batch
  → Poll until the text matches → restore the clipboard
```

## Roadmap

| # | Stage | Status |
| --- | --- | --- |
| 1 | Scaffold, build, tray, shortcut | Done |
| 2 | Windows platform layer: UI Automation, key injection, clipboard | Not started |
| 3 | Rewrite pipeline and self-test | Not started |
| 4 | Provider calls, settings and credentials | Not started |
| 5 | Settings window and overlay | Not started |
| 6 | Start at login, single instance, logging | Not started |
| 7 | NSIS installer and acceptance | Not started |

What runs today: the app starts in the tray, registers `Ctrl+Alt+E`, and writes one console line when the shortcut fires. The settings window is a placeholder.

## Development

### Requirements

| Item | Version |
| --- | --- |
| OS | Windows 11, x64 |
| Rust | stable with host triple `x86_64-pc-windows-msvc`, plus the `rust-src` and `rust-analyzer` components |
| MSVC | VS 2022 Build Tools with the x64 toolchain and the Windows SDK |
| WebView2 | Ships with Windows 11 |
| Node | `^20.19.0` or `>=22.12.0` |
| pnpm | The version in the `packageManager` field of `package.json` |

### Commands

```powershell
pnpm install
```

installs the frontend dependencies. Start in development mode:

```powershell
pnpm tauri dev
```

Build the executable and the installer:

```powershell
pnpm tauri build
```

Output lands in `src-tauri/target/release/`: `prompt-rewriter.exe` runs on its own, and the installer is in `bundle/nsis/`.

Run these three in `src-tauri/` before committing. Continuous integration runs the same set:

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`pnpm build` builds the frontend alone. On machines with little memory, a release build can run out of memory from parallel compilation; lower `jobs` in `src-tauri/.cargo/config.toml`.

### Project layout

```
prompt-rewriter/
├── src/            frontend: Vue 3, plain JavaScript
│   ├── main.js
│   ├── App.vue
│   └── styles/     tokens.css (design tokens) · base.css
└── src-tauri/      core: Rust + Tauri 2
    ├── tauri.conf.json
    ├── icons/
    └── src/
        ├── lib.rs      wiring
        ├── tray.rs     tray icon and menu
        └── hotkey.rs   global shortcut
```

## Contributing

See [CONTRIBUTING.md](./CONTRIBUTING.md). Please report bugs and suggest features through issues. The community documents are written in Simplified Chinese; issues and pull requests in English are welcome.

## License

[MIT](./LICENSE).

The default system prompt was migrated from cc-prompt, whose core comes from cc-prompt-enhance-mod. Both are released under the MIT license. See [THIRD_PARTY_NOTICES.md](./THIRD_PARTY_NOTICES.md).

## Disclaimer

This is an independent tool. It is not affiliated with, endorsed by, or sponsored by Anthropic or OpenAI. Claude, Anthropic and OpenAI names and trademarks belong to their respective owners. The software is provided "as is", without warranty of any kind.
