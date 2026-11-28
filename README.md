<h1 align="center">Wellsaid Labs Pro - AI Voiceover Studio for Windows 10/11</h1>

<p align="center"><i>A desktop application for generating natural-sounding voiceovers from typed scripts using selectable AI voices with pacing, pitch, and export controls. This page documents system requirements, configuration paths, CLI flags, keyboard shortcuts, and troubleshooting for Windows 10/11 users, IT admins, and content producers deploying it at scale.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ffa500?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Wellsaid Labs Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://abenat1997.github.io/wellsaid-labs-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Wellsaid Labs Pro runs as a native Windows desktop client (WinUI shell) backed by a local render agent and an authenticated cloud synthesis endpoint. Scripts are staged locally, synthesized to WAV/MP3, and cached for re-export.

### What It Does

Converts plain text or SSML-tagged scripts into spoken audio, applying per-voice pacing, pitch, emphasis, and pronunciation overrides before exporting to WAV, MP3, or OGG for video, e-learning, and podcast pipelines.

### Who It Is For

Instructional designers, video editors, podcast producers, accessibility teams, and IT administrators who need repeatable voiceover output and scripted (CLI) batch generation across a Windows fleet.

### What Ships in the Build

The installer bundles the desktop client, the `wsay` command-line helper, a local render agent service, a bundled voice-cache directory, and a sample script project. Cloud voice models are fetched on first sign-in, not baked into the MSIX.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 or later |
| CPU | 4-core x64, SSE4.2 | 8-core x64 with AVX2 |
| RAM | 8 GB | 16 GB or more |
| GPU / display | DirectX 11 integrated, 1280x720 | Discrete GPU, 1920x1080 |
| Storage | 2 GB free (client + cache) | 20 GB SSD for project and voice cache |
| Account / network | Wellsaid account, 5 Mbps | 25 Mbps symmetric for low-latency synthesis |

## Key Features

* **Voice Library** , select from licensed AI voices filtered by locale, gender, and style.
* **Pacing and Pitch Controls** , adjust words-per-minute, pitch semitones, and pause length per paragraph.
* **SSML Editor** , inject break, emphasis, and phoneme tags into the script with live validation.
* **Batch Render Queue** , queue multiple scripts and export them sequentially to a target folder.
* **Pronunciation Dictionary** , define custom word-to-phoneme mappings stored per project.
* **Timeline Preview** , scrub generated audio against word-level timestamps before export.
* **Format Export** , write WAV 48 kHz/24-bit, MP3 320 kbps, or OGG Vorbis with loudness normalization.
* **CLI Batch Mode** , invoke `wsay` to render script folders headlessly for CI or scheduled jobs.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\WellsaidLabs\Pro\config.json` | Per-user client settings, voice defaults, export presets |
| `%LOCALAPPDATA%\WellsaidLabs\Pro\cache\voices` | Downloaded voice model blobs and manifests |
| `%APPDATA%\WellsaidLabs\Pro\projects` | Project files including scripts and pronunciation dictionaries |
| `%PROGRAMDATA%\WellsaidLabs\Pro\agent.log` | Local render agent service log (rotated daily) |
| `%PROGRAMDATA%\WellsaidLabs\Pro\policies.json` | Machine-wide policy overrides applied before user config |

| Setting | Default | Notes |
|---|---|---|
| `autoStartAgent` | `true` | Starts the render agent at sign-in; disable for locked-down images |
| `updateChannel` | `stable` | Options: `stable`, `beta`, `lts`; `lts` pins to a quarterly build |
| `logLevel` | `info` | Options: `error`, `warn`, `info`, `debug`; `debug` logs SSML expansion |
| `telemetryEnabled` | `true` | Anonymous usage metrics; policy can force-disable |
| `defaultExportFormat` | `wav` | Options: `wav`, `mp3`, `ogg` |
| `networkTimeoutSeconds` | `30` | Synthesis request timeout; raise for slow links |
| `hotkeyCapture` | `Ctrl+Alt+R` | Global hotkey to start/stop recording of a dictation pad |

## Engine Comparison

| Engine | Voices available | Typical synthesis latency | Max script length | Best for |
|---|---|---|---|---|
| `neural-hd` | 40+ | 1.8 s per 100 words | 5,000 chars | Final video and broadcast voiceover |
| `neural-standard` | 60+ | 900 ms per 100 words | 5,000 chars | E-learning modules with fast iteration |
| `neural-fast` | 30+ | 400 ms per 100 words | 2,500 chars | Draft review and podcast scratch tracks |
| `offline-lite` | 8 | 2.5 s per 100 words | 1,000 chars | Air-gapped or metered-network environments |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| New project | `Ctrl+N` |
| Open project | `Ctrl+O` |
| Save project | `Ctrl+S` |
| Synthesize current script | `F5` |
| Stop synthesis | `Shift+F5` |
| Export audio | `Ctrl+E` |
| Toggle pronunciation dictionary | `Ctrl+D` |
| Toggle timeline preview | `Ctrl+T` |
| Global hotkey: start/stop dictation pad | `Ctrl+Alt+R` |
| Open settings | `Ctrl+,` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--script` | file path | Path to the .txt or .ssml script to render |
| `--voice` | voice id | Selects the AI voice by id from the library |
| `--engine` | `neural-hd` etc. | Chooses the synthesis engine tier |
| `--format` | `wav` / `mp3` / `ogg` | Output container and codec |
| `--out` | directory | Destination folder for rendered audio |
| `--dict` | file path | Pronunciation dictionary applied to the script |
| `--no-agent` | none | Runs one-shot without the resident agent service |
| `--log-level` | `error`/`warn`/`info`/`debug` | Overrides config.json log verbosity for this run |

```bash
wsay --script "C:\Scripts\module03.ssml" --voice ava-en-us --engine neural-hd --format wav --out "D:\Audio\Module03"
```

| Exit Code | Meaning |
|---|---|
| `0` | Synthesis completed and files written |
| `2` | Invalid argument or unknown voice id |
| `5` | Voice model missing from cache |
| `12` | Network or authentication failure |
| `20` | Script validation error (unclosed SSML tag, etc.) |

## Troubleshooting

### Synthesis stalls at "Preparing voice"

The render agent cannot reach the synthesis endpoint or is using a stale model manifest.

1. Confirm `%PROGRAMDATA%\WellsaidLabs\Pro\agent.log` shows an outbound HTTPS attempt.
2. Verify the proxy allows `synthesis.wellsaidlabs.example` on port 443.
3. Clear `%LOCALAPPDATA%\WellsaidLabs\Pro\cache\voices` and re-sign in.
4. Restart the `WellsaidLabs Render Agent` service from `services.msc`.

### Exported WAV is silent or truncated

The render completed but the target directory is filtered or a disk quota was hit.

1. Check available free space on the `--out` drive (2x expected file size).
2. Confirm Windows Defender Controlled Folder Access is not blocking writes.
3. Re-run with `--log-level debug` and inspect the last render block.
4. If using a network share, retry to a local path first.

### Global hotkey `Ctrl+Alt+R` does nothing

Another application has claimed the chord, or the agent is not running.

1. Open Settings, then Hotkeys, and rebind to an unused combination.
2. Verify the render agent is running in Task Manager.
3. Disable conflicting apps such as screen recorders or dictation tools.
4. Sign out and back in so the new binding registers with the shell.

### Cloud sign-in fails behind a corporate proxy

The client uses the system proxy but ignores PAC files in some builds.

1. Set `HTTPS_PROXY` in the user environment before launching the client.
2. Restart the render agent service so it inherits the environment.
3. If PAC is mandatory, configure it in Internet Options and reboot.
4. Collect a debug log and provide it to your admin for allowlisting.

## FAQ

### Can I render voiceovers without an internet connection?

Only via the `offline-lite` engine and its bundled voices, which must be pre-fetched while online. High-definition and standard neural voices require a live authenticated session.

### Does the CLI share projects and dictionaries with the desktop client?

Yes. `wsay` reads project files from `%APPDATA%\WellsaidLabs\Pro\projects` by default and respects `--dict` overrides. Renders performed via CLI appear in the client history.

### How do I freeze the install to a specific build across a fleet?

Set `updateChannel` to `lts` in `%PROGRAMDATA%\WellsaidLabs\Pro\policies.json` before first launch. The client will skip minor updates and only receive quarterly LTS builds.

## Notes

Wellsaid Labs Pro is a commercial product of Wellsaid Labs. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Feature availability, voice roster, and CLI flags may change between releases; consult the in-app changelog for the authoritative build-specific reference.