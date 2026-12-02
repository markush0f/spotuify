//! Native Spotify audio playback engine built on `librespot`.
//!
//! Streams 320 kbps Ogg Vorbis with gapless playback and ReplayGain loudness
//! normalisation, piping 32-bit float PCM (`f32`) directly into PipeWire
//! (`pw-cat`) or PulseAudio (`paplay`), with an `aplay` (`s16`) fallback.

use std::io::Write;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use librespot_core::session::Session;
use librespot_core::spotify_uri::SpotifyUri;
use librespot_playback::audio_backend::{Sink, SinkError, SinkResult};
use librespot_playback::config::{Bitrate, NormalisationMethod, NormalisationType, PlayerConfig};
use librespot_playback::convert::Converter;
use librespot_playback::decoder::AudioPacket;
use librespot_playback::mixer::softmixer::SoftMixer;
use librespot_playback::mixer::{Mixer, MixerConfig};
use librespot_playback::player::{Player, PlayerEvent as LibrespotEvent};
use tokio::sync::mpsc;

use crate::i18n::Language;

#[derive(Debug, Clone)]
pub enum PlayerEvent {
    Loading,
    Playing { position_ms: u32 },
    Paused { position_ms: u32 },
    TimeToPreloadNextTrack,
    EndOfTrack,
    Status(String),
    Error(String),
}

pub struct SpotifyPlayer {
    player: Arc<Player>,
    mixer: SoftMixer,
    last_preloaded_id: Option<String>,
    play_generation: Arc<AtomicU64>,
    lang: Language,
    pub events: mpsc::UnboundedReceiver<PlayerEvent>,
}

impl SpotifyPlayer {
    pub fn new(session: Session, initial_volume: u8, lang: Language) -> Result<Self, String> {
        let mixer = SoftMixer::open(MixerConfig::default())
            .map_err(|e| lang.tf("player.softmixer_error", &[("err", &e.to_string())]))?;
        mixer.set_volume(percent_to_u16(initial_volume));

        let (tx, rx) = mpsc::unbounded_channel();
        let sink_tx = tx.clone();
        let play_generation = Arc::new(AtomicU64::new(0));

        let player_config = PlayerConfig {
            bitrate: Bitrate::Bitrate320,
            gapless: true,
            normalisation: true,
            normalisation_type: NormalisationType::Auto,
            // Basic = pure ReplayGain capped at the track peak: no limiter, no pumping.
            normalisation_method: NormalisationMethod::Basic,
            ..PlayerConfig::default()
        };
        let player = Player::new(player_config, session, mixer.get_soft_volume(), move || {
            Box::new(PipeSink::new(sink_tx, lang))
        });

        let mut raw_events = player.get_player_event_channel();
        let retry_player = Arc::clone(&player);
        let retry_gen = Arc::clone(&play_generation);

        tokio::spawn(async move {
            let mut retry_uri: Option<SpotifyUri> = None;
            let mut retry_count: u8 = 0;

            while let Some(ev) = raw_events.recv().await {
                let mapped = match ev {
                    LibrespotEvent::Loading { .. } => Some(PlayerEvent::Loading),
                    LibrespotEvent::Playing { position_ms, .. } => {
                        retry_uri = None;
                        retry_count = 0;
                        Some(PlayerEvent::Playing { position_ms })
                    }
                    LibrespotEvent::Paused { position_ms, .. } => {
                        Some(PlayerEvent::Paused { position_ms })
                    }
                    LibrespotEvent::TimeToPreloadNextTrack { .. } => {
                        Some(PlayerEvent::TimeToPreloadNextTrack)
                    }
                    LibrespotEvent::EndOfTrack { .. } => {
                        retry_uri = None;
                        retry_count = 0;
                        Some(PlayerEvent::EndOfTrack)
                    }
                    LibrespotEvent::Unavailable { track_id, .. } => {
                        if retry_uri.as_ref() != Some(&track_id) {
                            retry_uri = Some(track_id.clone());
                            retry_count = 0;
                        }
                        if retry_count < 2 {
                            retry_count += 1;
                            let gen_snapshot = retry_gen.load(Ordering::Relaxed);
                            let p = Arc::clone(&retry_player);
                            let g = Arc::clone(&retry_gen);
                            tokio::spawn(async move {
                                tokio::time::sleep(Duration::from_millis(250)).await;
                                if g.load(Ordering::Relaxed) == gen_snapshot {
                                    p.load(track_id, true, 0);
                                }
                            });
                            Some(PlayerEvent::Status(
                                lang.t("player.loading_track").to_string(),
                            ))
                        } else {
                            Some(PlayerEvent::Error(
                                lang.t("player.track_unavailable").to_string(),
                            ))
                        }
                    }
                    _ => None,
                };
                if let Some(m) = mapped
                    && tx.send(m).is_err()
                {
                    break;
                }
            }
        });

        Ok(Self {
            player,
            mixer,
            last_preloaded_id: None,
            play_generation,
            lang,
            events: rx,
        })
    }

    pub fn play_track(&mut self, spotify_id: &str) -> Result<(), String> {
        let uri_str = format!("spotify:track:{spotify_id}");
        let uri = SpotifyUri::from_uri(&uri_str).map_err(|e| {
            self.lang.tf(
                "player.invalid_track_uri",
                &[("uri", &uri_str), ("err", &e.to_string())],
            )
        })?;
        self.play_generation.fetch_add(1, Ordering::Relaxed);
        self.last_preloaded_id = None;
        self.player.load(uri, true, 0);
        Ok(())
    }

    pub fn preload_track(&mut self, spotify_id: &str) {
        if self.last_preloaded_id.as_deref() == Some(spotify_id) {
            return;
        }
        let uri_str = format!("spotify:track:{spotify_id}");
        if let Ok(uri) = SpotifyUri::from_uri(&uri_str) {
            self.player.preload(uri);
            self.last_preloaded_id = Some(spotify_id.to_string());
        }
    }

    pub fn pause(&self) {
        self.player.pause();
    }

    pub fn resume(&self) {
        self.player.play();
    }

    pub fn seek_ms(&self, position_ms: u32) {
        self.player.seek(position_ms);
    }

    pub fn set_volume(&self, percent: u8, muted: bool) {
        let effective = if muted { 0 } else { percent };
        self.mixer.set_volume(percent_to_u16(effective));
    }

    pub fn stop(&self) {
        self.player.stop();
    }
}

fn percent_to_u16(percent: u8) -> u16 {
    let clamped = percent.min(100) as u32;
    ((clamped * u16::MAX as u32) / 100) as u16
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SinkFormat {
    F32,
    S16,
}

impl SinkFormat {
    fn label(self) -> &'static str {
        match self {
            Self::F32 => "320k f32",
            Self::S16 => "320k s16",
        }
    }
}

/// Keeps a persistent audio sink process (`pw-cat`, `paplay`, or `aplay`)
/// open across pauses and track changes to eliminate stream startup latency.
struct PipeSink {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    backend_name: Option<&'static str>,
    format: SinkFormat,
    byte_buf: Vec<u8>,
    event_tx: mpsc::UnboundedSender<PlayerEvent>,
    lang: Language,
}

impl PipeSink {
    fn new(event_tx: mpsc::UnboundedSender<PlayerEvent>, lang: Language) -> Self {
        Self {
            child: None,
            stdin: None,
            backend_name: None,
            format: SinkFormat::F32,
            byte_buf: Vec::with_capacity(16384),
            event_tx,
            lang,
        }
    }

    fn spawn_audio_process(lang: Language) -> Result<(&'static str, SinkFormat, Child), String> {
        let candidates: &[(&'static str, SinkFormat, &[&str])] = &[
            (
                "pw-cat",
                SinkFormat::F32,
                &[
                    "--playback",
                    "--raw",
                    "--rate",
                    "44100",
                    "--channels",
                    "2",
                    "--format",
                    "f32",
                    "--quality",
                    "14",
                    "--latency",
                    "100ms",
                    "--media-role",
                    "Music",
                    "--properties",
                    "application.name=Spotuify media.name=Spotuify",
                    "-",
                ],
            ),
            (
                "paplay",
                SinkFormat::F32,
                &[
                    "--raw",
                    "--rate=44100",
                    "--channels=2",
                    "--format=float32le",
                    "--latency-msec=100",
                    "--client-name=Spotuify",
                    "--property=media.role=music",
                ],
            ),
            (
                "aplay",
                SinkFormat::S16,
                &[
                    "-q", "-f", "S16_LE", "-c", "2", "-r", "44100", "-t", "raw", "-",
                ],
            ),
        ];

        for (bin, format, args) in candidates {
            if let Ok(child) = Command::new(bin)
                .args(*args)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                return Ok((bin, *format, child));
            }
        }

        Err(lang.t("player.no_audio_backend").to_string())
    }

    fn ensure_started(&mut self) -> SinkResult<()> {
        if self.stdin.is_some() {
            return Ok(());
        }
        let (name, format, mut child) = Self::spawn_audio_process(self.lang).map_err(|e| {
            let _ = self.event_tx.send(PlayerEvent::Error(e.clone()));
            SinkError::ConnectionRefused(e)
        })?;
        let stdin = child.stdin.take().ok_or_else(|| {
            SinkError::NotConnected(self.lang.t("player.stdin_unavailable").to_string())
        })?;
        let _ = self.event_tx.send(PlayerEvent::Status(self.lang.tf(
            "player.audio_active",
            &[("backend", name), ("format", format.label())],
        )));
        self.backend_name = Some(name);
        self.format = format;
        self.stdin = Some(stdin);
        self.child = Some(child);
        Ok(())
    }

    fn shutdown_child(&mut self) {
        self.stdin.take();
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Sink for PipeSink {
    fn start(&mut self) -> SinkResult<()> {
        self.ensure_started()
    }

    fn stop(&mut self) -> SinkResult<()> {
        // Keep the low-latency PipeWire stream warm across track switches and pauses
        // so the next track starts with 0ms sink startup overhead.
        if let Some(stdin) = self.stdin.as_mut() {
            let _ = stdin.flush();
        }
        Ok(())
    }

    fn write(&mut self, packet: AudioPacket, converter: &mut Converter) -> SinkResult<()> {
        self.ensure_started()?;

        match packet {
            AudioPacket::Samples(samples) => {
                encode_pcm_samples(&samples, self.format, converter, &mut self.byte_buf);
            }
            AudioPacket::Raw(bytes) => {
                self.byte_buf.clear();
                self.byte_buf.extend_from_slice(&bytes);
            }
        }

        let write_res = self
            .stdin
            .as_mut()
            .ok_or_else(|| {
                SinkError::NotConnected(self.lang.t("player.audio_sink_closed").to_string())
            })?
            .write_all(&self.byte_buf);

        if write_res.is_err() {
            // Auto-recover once if the audio daemon restarted
            self.shutdown_child();
            self.ensure_started()?;
            self.stdin
                .as_mut()
                .ok_or_else(|| {
                    SinkError::NotConnected(self.lang.t("player.audio_sink_closed").to_string())
                })?
                .write_all(&self.byte_buf)
                .map_err(|e| {
                    let msg = self.lang.tf(
                        "player.audio_write_error",
                        &[
                            ("backend", self.backend_name.unwrap_or("sink")),
                            ("err", &e.to_string()),
                        ],
                    );
                    let _ = self.event_tx.send(PlayerEvent::Error(msg.clone()));
                    SinkError::OnWrite(msg)
                })?;
        }
        Ok(())
    }
}

impl Drop for PipeSink {
    fn drop(&mut self) {
        self.shutdown_child();
    }
}

fn encode_pcm_samples(
    samples: &[f64],
    format: SinkFormat,
    converter: &mut Converter,
    out: &mut Vec<u8>,
) {
    out.clear();
    match format {
        SinkFormat::F32 => {
            let f32s = converter.f64_to_f32(samples);
            out.reserve(f32s.len() * 4);
            for sample in f32s {
                out.extend_from_slice(&sample.to_le_bytes());
            }
        }
        SinkFormat::S16 => {
            let s16s = converter.f64_to_s16(samples);
            out.reserve(s16s.len() * 2);
            for sample in s16s {
                out.extend_from_slice(&sample.to_le_bytes());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_volume_percentage_correctly() {
        assert_eq!(percent_to_u16(0), 0);
        assert_eq!(percent_to_u16(100), u16::MAX);
        assert_eq!(percent_to_u16(150), u16::MAX);
        assert!(percent_to_u16(50) > 32000 && percent_to_u16(50) < 33000);
    }

    #[test]
    fn encodes_f32_and_s16_pcm_bytes() {
        let mut converter = Converter::new(None);
        let samples = [0.0_f64, 0.5, -0.5, 1.0];
        let mut buf = Vec::new();

        encode_pcm_samples(&samples, SinkFormat::F32, &mut converter, &mut buf);
        assert_eq!(buf.len(), samples.len() * 4);
        let decoded: Vec<f32> = buf
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect();
        assert!((decoded[1] - 0.5).abs() < 1e-6);
        assert!((decoded[2] + 0.5).abs() < 1e-6);

        encode_pcm_samples(&samples, SinkFormat::S16, &mut converter, &mut buf);
        assert_eq!(buf.len(), samples.len() * 2);
    }
}
