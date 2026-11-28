<p align="center">
  <img src="logo.png" alt="Spotuify Logo" width="140" />
</p>

<h1 align="center">SPOTUIFY</h1>

<p align="center">
  A modern terminal Spotify client written in <strong>Rust</strong>, featuring a rich terminal UI (<code>ratatui</code> + <code>ratatui-image</code>) and a native high-fidelity audio engine (<code>librespot</code> + PipeWire <code>320k f32</code>).
</p>

<p align="center">
  <img src="assets/screenshot.png" alt="Spotuify TUI Screenshot" width="900" />
</p>

---

## Features

- **Modern Terminal UI (`ratatui` + `ratatui-image`)**:
  - Unified full-width header with embedded logo, Home button, live search bar, navigation controls, and user profile badge.
  - Library sidebar with vector icon, real playlist covers, and rounded gradient fallback thumbnails.
  - *Now Playing* right panel with high-resolution album artwork and an expanded **Up Next** queue (up to 20 tracks).
  - Bottom player dock with anti-aliased vector transport controls, interactive progress scrubber, animated audio equalizer, and volume slider.
  - Automatic detection of the best terminal graphics protocol (**Kitty**, **Sixel**, **iTerm2**, or **Halfblocks** fallback).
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

## Requirements

- **Rust** (edition 2024 / recent toolchain).
- **Spotify Premium account** (required by `librespot` and Spotify Development Mode).
- **Linux audio**: `pw-cat` (PipeWire, recommended), `paplay` (PulseAudio), or `aplay` (ALSA).
- 24-bit truecolor terminal (**Kitty**, **Ghostty**, **WezTerm**, **Alacritty**, or **Foot** recommended for crisp artwork and vector icons).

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

## Usage

```bash
# Run with your Spotify account (opens OAuth on first run and caches the session)
cargo run

# Run in offline demo mode (no login or API required)
cargo run -- --demo

# Run with a specific language (defaults to English: en | es)
cargo run -- --lang es
SPOTUIFY_LANG=es cargo run -- --demo

# Log out and clear cached session
cargo run -- --logout

# Build an optimized release binary for distribution (thin LTO + strip)
cargo build --profile dist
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

## Architecture

```text
src/
├── main.rs            # Event loop (keyboard, mouse, audio events, async API)
├── app/
│   ├── mod.rs         # Core App state, public types, playback & cover accessors
│   ├── hit_map.rs     # Zero-allocation UiHitMap for mouse hit-testing
│   ├── search.rs      # Global search, artists/albums, detail views & pagination
│   ├── input.rs       # Keyboard navigation & shortcuts
│   ├── mouse.rs       # Zero-clone mouse click, drag & scroll handling
│   └── demo.rs        # Offline --demo data & search fixtures
├── ui/
│   ├── mod.rs         # Theme palette, draw() orchestrator & shared helpers
│   ├── header.rs      # Unified top bar (logo, Home, search pill, profile)
│   ├── sidebar.rs     # Library panel, vector icon, playlist cards & scrollbar
│   ├── banner.rs      # Playlist/artist/album hero banner & mode tabs
│   ├── tables.rs      # Tracks, Artists, and Albums interactive tables
│   ├── now_playing.rs # Right panel (high-res cover, metadata & Up Next queue)
│   └── player_bar.rs  # Bottom dock (scrubber, vector controls, equalizer, volume)
├── player.rs          # librespot audio engine (320 kbps, normalisation, PipeWire f32)
├── player_icons.rs    # Anti-aliased vector icon renderer and embedded app logo
├── i18n.rs            # TOML-backed localization loader (locales/en.toml, locales/es.toml)
├── spotify_api.rs     # Spotify Web API client (2026 Dev Mode) + librespot-metadata
├── covers.rs          # Async cover art download, disk cache, and Lanczos3 encoding
└── auth.rs            # OAuth PKCE flow and persistent librespot session
```

---

## Tests

```bash
cargo test
```
