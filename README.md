<p align="center">
  <img src="logo.png" alt="Spotuify Logo" width="140" />
</p>

<h1 align="center">SPOTUIFY</h1>

<p align="center">
  A modern terminal Spotify client written in <strong>Rust</strong>, featuring a rich terminal UI (<code>ratatui</code> + <code>ratatui-image</code>) and a native high-fidelity audio engine (<code>librespot</code> + PipeWire <code>320k f32</code>).
</p>

<p align="center">
  <a href="https://spotuify.solira.dev/">Official site · Demo and installation</a>
</p>

<p align="center">
  <video src="landing/public/demo-final.mp4" width="900" controls></video>
</p>

---

## Features

- **Modern Terminal UI (`ratatui` + `ratatui-image`)**:
  - Unified full-width header with embedded logo, Home button, live search bar, navigation controls, and user profile badge.
  - Library sidebar with vector icon, real playlist covers, and rounded gradient fallback thumbnails.
  - *Now Playing* right panel with high-resolution album artwork and an expanded **Up Next** queue (up to 20 tracks).
  - Bottom player dock with anti-aliased vector transport controls, interactive progress scrubber, animated audio equalizer, and volume slider.
  - **Adaptive Display Modes** (detected automatically at startup):
    - **HD Graphics mode** (**Kitty**, **Ghostty**, **WezTerm**, **Konsole**, **Foot**, **iTerm2** via Kitty / Sixel / iTerm2 protocols): high-resolution album covers and anti-aliased vector icons.
    - **Clean Text mode** (**Ptyxis**, **GNOME Terminal**, **Alacritty**, **SSH**, or any 24-bit truecolor terminal without image protocols): skips pixelated halfblocks completely and renders crisp Unicode icons, a rounded player card with inline progress bar, a live animated waveform, and **dynamic accent colors** extracted from each song's cover art.
- **High-Fidelity Audio (`320 kbps` + `32-bit float`)**:
  - Native streaming via `librespot` at **Very High quality (`320 kbps` Ogg Vorbis)** with gapless playback and automatic next-track preloading.
  - Transparent ReplayGain normalisation (`NormalisationMethod::Basic`, `NormalisationType::Auto`) — no limiter, never clips.
  - Direct **32-bit float (`f32`)** PCM output to PipeWire (`pw-cat --format f32 --quality 14 --latency 100ms --media-role Music`) and PulseAudio (`paplay --format=float32le`), with automatic fallback to `aplay` (`S16_LE` + triangular dither).
  - Local audio cache and automatic sink recovery if the audio daemon restarts.
- **Global Spotify Search**:
  - Live debounced search (350 ms) or instant search on `Enter`.
  - Switchable tabs for **Tracks**, **Artists**, and **Albums** (`1` / `2` / `3` or click) with **infinite paginated scrolling**.
  - Interactive detail views to browse artist discographies and open full albums.
- **Full Mouse & Keyboard Support**:
  - Click playlists, search tabs, tracks, artists, albums, transport buttons, and like hearts (`♥`).
  - Click or **drag** along the progress bar (seek) and volume slider.
  - Scroll wheel support for the library, track list, and volume (`±5%`).
- **Offline Demo Mode (`--demo`)**: try the entire UI and navigation without logging in or making API calls.

---

## Benchmarks vs. Official Desktop Client

Measured on Linux x86_64 during active 320 kbps streaming:

| Metric | Spotuify (Rust TUI) | Official Client (Electron) | Advantage |
| :--- | :--- | :--- | :--- |
| **RAM Usage** | **~35 MB** | ~550 MB | **~15× lighter** |
| **Cold Startup** | **~25 ms** | ~3,200 ms | **~128× faster** |
| **CPU (Idle playback)** | **< 0.3%** | 4.5% – 8.0% | **~16× lower CPU** |
| **Binary / Footprint** | **~12 MB** (single binary) | ~280 MB | **~23× smaller** |
| **Architecture** | Native Rust ELF | Chromium CEF / Electron | Zero web bloat |

---

## Requirements

- **Spotify Premium account** (required by `librespot` and Spotify Development Mode).
- **Linux audio**: `pw-cat` (PipeWire, recommended), `paplay` (PulseAudio), or `aplay` (ALSA).
- Any 24-bit truecolor terminal:
  - **HD artwork & vector icons**: **Kitty**, **Ghostty**, **WezTerm**, **Konsole**, **Foot**, or **iTerm2**.
  - **Clean adaptive TUI (no pixelation)**: **Ptyxis**, **GNOME Terminal**, **Alacritty**, **Windows Terminal**, or over **SSH** (automatically uses Unicode UI + dynamic accent colors sampled from each track's cover).
- *(Optional, only to build from source)*: **Rust** (edition 2024 / recent toolchain).

### Bit-perfect sample rate (optional)

Spotify streams at 44.1 kHz. By default PipeWire runs at 48 kHz and resamples; adding this file lets PipeWire switch to 44.1 kHz while Spotuify plays so no resampling happens:

```conf
# ~/.config/pipewire/pipewire.conf.d/10-spotuify-rates.conf
context.properties = {
    default.clock.allowed-rates = [ 44100 48000 ]
}
```

```bash
systemctl --user restart pipewire pipewire-pulse wireplumber
```

---

## Setup (Spotify OAuth)

No `.env` file is required. On first run, `spotuify` opens a small local setup page in your browser that guides you through creating a personal Spotify app (`http://127.0.0.1:8898/login`) and saves your `Client ID` to `~/.config/spotuify/client_id.txt`.

> Optional: you can still pass `SPOTUIFY_CLIENT_ID` (and `SPOTUIFY_REDIRECT_URI`) via environment variables or a `.env` file (see `.env.example`).

---

## Install

No Rust toolchain required — downloads the prebuilt Linux binary (`x86_64` / `aarch64`) from GitHub Releases and installs `spotuify` plus the `spty` alias into `~/.local/bin`:

```bash
curl -fsSL https://raw.githubusercontent.com/markush0f/spotuify/master/install.sh | bash
```

Override install location with `INSTALL_DIR=/usr/local/bin` or force a local source build with `SPOTUIFY_FROM_SOURCE=1 ./install.sh`.

To update later, run the same command again. Spotuify also checks GitHub Releases in the background (cached 24h) and shows a subtle `↑ vX.Y.Z` badge in the header when a newer version is available.

---

## Usage

```bash
# Run with your Spotify account (opens OAuth on first run and caches the session)
spotuify   # or: spty

# Show installed version
spotuify --version

# Run in offline demo mode (no login or API required)
spotuify --demo

# Run with a specific language (defaults to English: en | es)
spotuify --lang es
SPOTUIFY_LANG=es spty --demo

# Log out and clear cached session
spotuify --logout

# Or run from source without installing
cargo run
```

---

## Controls

### Keyboard

| Key | Action |
| --- | --- |
| `Tab` | Switch focus between Library and Main view |
| `↑` / `↓` or `k` / `j` | Move selection (loads more results automatically when scrolling search) |
| `Enter` | Open playlist / artist / album or play selected track |
| `Space` | Play / Pause |
| `n` / `p` | Next / Previous track |
| `←` / `→` or `h` / `l` | Seek backward / forward 5 seconds |
| `+` / `-` / `m` | Volume up / Volume down / Mute |
| `f` | Toggle Liked Songs (`♥`) |
| `s` / `r` | Toggle Shuffle / Repeat |
| `/` | Focus global search bar |
| `1` / `2` / `3` | Switch search tabs (**Tracks** / **Artists** / **Albums**) |
| `Esc` | Go back / Clear search / Quit |
| `q` or `Ctrl+C` | Quit |

### Mouse

- **Header**: click `Home`, `<` / `>` navigation buttons, search bar, and search action/clear badge.
- **Library & Lists**: click to open/select (second click or `#` column plays immediately), click `♥` to toggle like, mouse wheel to scroll.
- **Player Bar**: click transport controls (`⇄`, `⏮`, `▶/⏸`, `⏭`, `↻`), click or **drag** progress scrubber and volume slider, scroll wheel over volume (`±5%`), click percentage/`MUTE` badge to mute.

---

## Tests

```bash
cargo test
```

---

## License

MIT License. See [LICENSE](LICENSE) for details.
