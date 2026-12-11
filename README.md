# Voice Gecko

[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen.svg)](CONTRIBUTING.md)

Instant voice-to-text dictation for desktop — free and open source.

Press a shortcut, speak, get text on your clipboard. Speech recognition runs on your device, and transcripts stay there.

| | |
|---|---|
| **Download** | [voicegecko.dev/download](https://www.voicegecko.dev/download) · [GitHub Releases](https://github.com/Lukem121/voicegecko-releases/releases) |
| **Website** | [voicegecko.dev](https://www.voicegecko.dev) |
| **Discord** | [Join](https://discord.gg/wfMY47mUvM) |
| **Security** | [SECURITY.md](SECURITY.md) |

## Download (recommended)

Most people should install a release build — no Node, Rust, or database setup.

1. Go to **[voicegecko.dev/download](https://www.voicegecko.dev/download)** (or [GitHub Releases](https://github.com/Lukem121/voicegecko-releases/releases))
2. Install the Windows `.msi` from the newest Full release.
3. On first launch, speech models download once — then dictation works offline

Every desktop feature is free. The app runs without an account, subscription, or hosted database.

> **Releases may lag behind `main`.** VoiceGecko is maintained by one person, and fixes land in this repo well before a release is cut. If you hit a bug, check whether it is already fixed on `main` and build from source (below) rather than waiting for a release.

## Build the Windows installer from source

Prerequisites: [Git](https://git-scm.com/), [Node 22.14+](https://nodejs.org/), [pnpm](https://pnpm.io/installation) 10+, [Rust](https://rustup.rs/) (stable, MSVC toolchain), [.NET 8 SDK](https://dotnet.microsoft.com/download) for the Whisper sidecar, and Visual Studio Build Tools with the "Desktop development with C++" workload.

```powershell
git clone https://github.com/Lukem121/voicegecko.git
cd voicegecko
pnpm install
cd apps/desktop
pnpm exec tauri build --bundles msi
```

The installer is written to `target/release/bundle/msi/`. Quit VoiceGecko from the system tray, then run it; your settings, history and downloaded models carry over.

A message at the end of the build about a missing `TAURI_SIGNING_PRIVATE_KEY` is expected: it only affects signing for auto-updates, and the `.msi` is still produced. Locally built installers are unsigned, so Windows SmartScreen may ask you to confirm.

To update later: `git pull`, `pnpm install`, and rebuild.

## Privacy

- Dictation runs on-device
- Transcripts and dictionary words stay in local SQLite
- App updates use public GitHub releases.

## Develop from source

```bash
git clone https://github.com/Lukem121/voicegecko.git
cd voicegecko
pnpm install
pnpm dev:web           # Next.js site
```

Desktop (Rust required):

```bash
cd apps/desktop && pnpm dev
```

Whisper GPU sidecar binaries are **not** in git — build them when packaging ([docs/sidecar.md](docs/sidecar.md)). Day-to-day `pnpm dev` can download speech models on first use.

See [CONTRIBUTING.md](CONTRIBUTING.md). Prerequisites: Node 22.14+, PNPM 9.6+, Rust for desktop.

| Command | Description |
|---------|-------------|
| `pnpm build` | Build workspace |
| `pnpm lint` / `pnpm format` | Ultracite |
| `pnpm typecheck` | Typecheck |

## Monorepo

| Path | Role |
|------|------|
| `apps/desktop` | Tauri desktop app |
| `apps/web` | Static Next.js website |
| `packages/*` | Shared UI and local utilities |

Compare optional speech models in **Settings → Speed & accuracy**. See the [benchmark guide](apps/desktop/benchmarks/README.md).

## Sponsors

Sponsored by [**Social Fetch**](https://www.socialfetch.dev/) — social media scraper API for 21 platforms. Profiles, posts, transcripts, and metrics with live data and consistent fields. [100 free credits](https://www.socialfetch.dev/) · [Docs](https://www.socialfetch.dev/docs)

## Community

- [Contributing](CONTRIBUTING.md) · [Code of Conduct](CODE_OF_CONDUCT.md) · [Security](SECURITY.md)
- [Discord](https://discord.gg/wfMY47mUvM)

## License

[MIT](LICENSE) © Social Freak Limited (trading as Voice Gecko). Third-party speech models and dependencies retain their own licenses. See the [model guide](apps/desktop/benchmarks/README.md).
