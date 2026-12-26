<div align="center">

[Deutsch](README.md) · **English**

<img src="docs/images/app-icon.svg" width="112" alt="Logo: vinyl record with a coral center">

# yt-dpl-suite

**Download videos and music without the command line.**<br>
Paste a link, check the preview, pick a quality, done.

[![Tests](https://github.com/MESTE92/yt-dpl-suite/actions/workflows/tests.yml/badge.svg)](https://github.com/MESTE92/yt-dpl-suite/actions/workflows/tests.yml)
![Windows, macOS, Linux](https://img.shields.io/badge/Windows%20·%20macOS%20·%20Linux-23262d)
![Tauri 2](https://img.shields.io/badge/Tauri-2-5ec8ff?logo=tauri&logoColor=white&labelColor=23262d)
![React 19](https://img.shields.io/badge/React-19-7fd6a0?logo=react&logoColor=white&labelColor=23262d)
![Rust](https://img.shields.io/badge/Rust-2024-ff6b5e?logo=rust&logoColor=white&labelColor=23262d)
[![License: AGPL 3.0](https://img.shields.io/badge/License-AGPL%203.0-b9a2ff?labelColor=23262d)](LICENSE)

<img src="docs/images/en/preview.png" width="820" alt="Download page with a video preview, file name and quality options">

</div>

yt-dpl-suite is a desktop app for [yt-dlp](https://github.com/yt-dlp/yt-dlp). It takes care of the tedious parts: installing the tools, keeping them up to date and knowing the right options.

## What it does

- **Preview before you download**, with title, channel, duration and a file name you can change
- **Video** as MP4 in best quality, 1080p or 720p
- **Audio only** as MP3, Opus or M4A
- **Queue** with pause, resume and retry. Two downloads run at a time, the rest wait their turn.
- **Picks up after a restart:** unfinished downloads continue where they left off.
- **Sets itself up:** yt-dlp, ffmpeg and Deno are downloaded, verified and kept up to date. If you already have them installed, the app uses your versions and leaves them untouched.
- **Accessible:** keyboard and screen reader support, three text sizes, high contrast and reduced motion
- **English and German**, plus seven accent colors

## Screenshots

<table>
  <tr>
    <td width="50%"><img src="docs/images/en/queue.png" alt="Queue with running, waiting and failed downloads"><br><sub><b>Queue</b> · errors are explained and can be retried</sub></td>
    <td width="50%"><img src="docs/images/en/audio-only.png" alt="Empty download page in audio mode with a sky blue vinyl record"><br><sub><b>Audio only</b> · the record spins, and spins faster while loading</sub></td>
  </tr>
  <tr>
    <td><img src="docs/images/en/completed.png" alt="List of finished downloads with buttons to play them and show them in their folder"><br><sub><b>Completed</b> · play a file or show it in its folder</sub></td>
    <td><img src="docs/images/en/settings.png" alt="Settings with language, folder, accent color and default preset"><br><sub><b>Settings</b> · changes are visible right away</sub></td>
  </tr>
  <tr>
    <td><img src="docs/images/en/high-contrast.png" alt="Queue in high contrast on a black background"><br><sub><b>High contrast</b> · black, white and one accent color</sub></td>
    <td><img src="docs/images/en/setup.png" alt="Setup with progress for yt-dlp, ffmpeg and Deno"><br><sub><b>First start</b> · the app fetches what it needs</sub></td>
  </tr>
</table>

## Installation

Ready-made installers are built by the [“Installer” workflow](https://github.com/MESTE92/yt-dpl-suite/actions/workflows/installers.yml). Open the latest successful run and download the file for your system under “Artifacts”. You need to be signed in to GitHub for this.

| System | File |
|---|---|
| Windows 10 and 11 (x64) | `-setup.exe` |
| macOS 12 or later, Apple Silicon or Intel | `.dmg` |
| Linux (x64) | `.AppImage` or `.deb` |

The installers are not yet signed with a paid certificate, so your system will ask for confirmation the first time:

- **macOS:** Open the app once and dismiss the message. Then go to *System Settings → Privacy & Security* and click *Open Anyway*.
- **Windows:** In the blue window, click *More info* and then *Run anyway*.

## Security

- Every downloaded tool is **verified with SHA-256** and test-started before it is used. If anything fails, the old version stays in place.
- The user interface **cannot start programs** or pass file paths. It only knows a short, fixed list of commands.
- Links and file names **never pass through a shell** and cannot trigger yt-dlp options.
- Existing files are **never overwritten**. “Remove” only deletes the list entry.
- No accounts, no tracking, no ads. The app only connects to the video site and to the sources of the three tools.

## Development

You need [Node.js](https://nodejs.org) 22 or later, [Rust](https://rustup.rs) and the [system packages for Tauri](https://tauri.app/start/prerequisites/).

```bash
npm install
npm run tauri dev      # start the app
npm run dev            # user interface only, in the browser with sample data
npm run tauri build    # build an installer for your own system
```

| Command | Checks |
|---|---|
| `npm test` | logic and pages of the user interface |
| `npm run test:e2e` | user flows and accessibility in Chromium and WebKit |
| `npm run test:rust` | downloads, queue and updates, using stand-in tools |
| `npm run screenshots` | regenerates the images on this page |

[docs/ARCHITEKTUR.md](docs/ARCHITEKTUR.md) explains how the parts work together. That document and the code comments are in German.

## License

Copyright © 2026 MESTE92. yt-dpl-suite is licensed under the [GNU Affero General Public License 3.0](LICENSE) (version 3 only).

You are free to use, modify and share the app. If you pass it on, modified or not, the complete source code must be available under the same license. This also applies if you offer a modified version over a network. There is no warranty.

## Legal

Only download content you are allowed to download, such as your own videos or freely licensed works. Respect copyright and the terms of each site.

This app is not an official product of the projects it uses. It downloads them from their own sources and does not ship them: [yt-dlp](https://github.com/yt-dlp/yt-dlp) (Unlicense), [ffmpeg](https://ffmpeg.org) (GPL 3.0) and [Deno](https://deno.com) (MIT). The fonts [Outfit](https://github.com/Outfitio/Outfit-Fonts) and [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) are licensed under the SIL Open Font License.

---

<div align="center"><sub>Idea and design by <a href="https://github.com/MESTE92">MESTE92</a>, built with <a href="https://claude.com/claude-code">Claude Code</a>.</sub></div>
