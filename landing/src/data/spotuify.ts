export const REPO_URL = 'https://github.com/markush0f/spotuify';

export interface MetricItem {
  flag: string;
  value: string;
  label: string;
  detail: string;
}

export const METRICS: MetricItem[] = [
  {
    flag: '--quality',
    value: '320 kbps',
    label: 'High-Fidelity Audio',
    detail: 'Gapless playback with automatic next-track preloading',
  },
  {
    flag: '--latency',
    value: '100 ms',
    label: 'Glitch-Free Playback',
    detail: 'Direct studio-grade audio output with auto recovery',
  },
  {
    flag: '--graphics',
    value: 'Adaptive',
    label: 'HD Art or Clean TUI',
    detail: 'HD covers on Kitty/Sixel/iTerm2; cover-colored TUI everywhere else',
  },
  {
    flag: '--footprint',
    value: 'Zero Bloat',
    label: 'Lightweight Native App',
    detail: 'Instant startup with no heavy browser window running',
  },
];

export interface FeatureItem {
  code: string;
  tag: string;
  title: string;
  description: string;
  highlights: string[];
  span?: 'wide';
}

export const FEATURES: FeatureItem[] = [
  {
    code: '01',
    tag: 'WORKSPACE',
    title: 'A full Spotify workspace — right inside your shell',
    description:
      'Unified top bar with live search, a library sidebar with real playlist covers, a Now Playing panel with an expanded 20-track Up Next queue, and a bottom player dock with vector transport controls.',
    highlights: [
      'HD covers & vector icons on Kitty, Sixel, and iTerm2 terminals',
      'Zero-pixelation text mode with dynamic cover-extracted accent colors',
      'Responsive layout that adapts to any terminal split',
    ],
    span: 'wide',
  },
  {
    code: '02',
    tag: 'AUDIO',
    title: 'Studio-grade playback built in',
    description:
      'Streams directly from your terminal with gapless transitions, transparent ReplayGain normalisation (no limiter, never clips), and 32-bit float PCM output.',
    highlights: [
      'PipeWire quality 14 (100 ms) & optional bit-perfect 44.1 kHz',
      'No separate background daemon required',
      'Automatic recovery if your audio service restarts',
    ],
  },
  {
    code: '03',
    tag: 'SEARCH',
    title: 'Global search across Tracks, Artists & Albums',
    description:
      'Live debounced search as you type or instant lookup on Enter. Switch tabs with 1, 2, or 3, scroll infinitely with automatic pagination, and open full artist discographies.',
    highlights: [
      'Instant tab switching (Tracks / Artists / Albums)',
      'Infinite paginated scrolling',
      'Interactive artist & full album detail views',
    ],
  },
  {
    code: '04',
    tag: 'CONTROLS',
    title: 'Keyboard-first, with full mouse support',
    description:
      'Navigate at full speed with Vim-friendly bindings, or click, drag, and scroll anything on screen — from playlists and hearts to the timeline and volume bar.',
    highlights: [
      'Click or drag progress scrubber & volume slider',
      'Scroll wheel on library, tracks, and volume (±5%)',
      'Single-keystroke like (f), shuffle (s), repeat (r)',
    ],
  },
  {
    code: '05',
    tag: 'DEMO MODE',
    title: 'Explore everything offline with --demo',
    description:
      'Launch the entire interface immediately without logging in or making network requests. Browse playlists, test search, and verify your terminal graphics in seconds.',
    highlights: [
      'Zero credentials or setup required',
      'Built-in playlists, tracks, covers & local search',
      'Ideal for previewing before connecting your account',
    ],
  },
];

export interface ShortcutItem {
  keys: string[];
  action: string;
}

export const KEYBOARD_SHORTCUTS: ShortcutItem[] = [
  { keys: ['Tab'], action: 'Switch focus between Library and Main view' },
  { keys: ['↑', '↓'], action: 'Move selection (or k / j, auto-loads more search results)' },
  { keys: ['Enter'], action: 'Open playlist, artist, album, or play track' },
  { keys: ['Space'], action: 'Play / Pause current track' },
  { keys: ['n', 'p'], action: 'Next / Previous track' },
  { keys: ['←', '→'], action: 'Seek backward / forward 5s (or h / l)' },
  { keys: ['+', '-', 'm'], action: 'Volume up / Volume down / Mute' },
  { keys: ['f'], action: 'Toggle Liked Songs (♥)' },
  { keys: ['s', 'r'], action: 'Toggle Shuffle / Repeat' },
  { keys: ['/'], action: 'Focus global search bar' },
  { keys: ['1', '2', '3'], action: 'Switch search tabs (Tracks / Artists / Albums)' },
  { keys: ['Esc'], action: 'Go back / Clear search / Quit' },
  { keys: ['q'], action: 'Quit Spotuify (or Ctrl+C)' },
];

export const MOUSE_CONTROLS = [
  {
    zone: 'Header Bar',
    detail: 'Click Home, < / > history navigation, search bar, and clear/search badge.',
  },
  {
    zone: 'Library & Lists',
    detail: 'Click to select or open (second click or # column plays immediately), click ♥ to toggle like, scroll wheel to browse.',
  },
  {
    zone: 'Player Dock',
    detail: 'Click transport controls (⇄ ⏮ ▶/⏸ ⏭ ↻), click or drag progress scrubber and volume slider, scroll wheel over volume (±5%), click %/MUTE badge to mute.',
  },
];
