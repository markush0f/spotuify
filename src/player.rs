use std::io::Write;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use librespot_core::session::Session;
use librespot_core::spotify_uri::SpotifyUri;
use librespot_playback::audio_backend::{Sink, SinkError, SinkResult};
use librespot_playback::config::PlayerConfig;
use librespot_playback::convert::Converter;
use librespot_playback::decoder::AudioPacket;
use librespot_playback::mixer::softmixer::SoftMixer;
use librespot_playback::mixer::{Mixer, MixerConfig};
use librespot_playback::player::{Player, PlayerEvent as LibrespotEvent};
use tokio::sync::mpsc;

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
    pub events: mpsc::UnboundedReceiver<PlayerEvent>,
}

impl SpotifyPlayer {
    pub fn new(session: Session, initial_volume: u8) -> Result<Self, String> {
        let mixer = SoftMixer::open(MixerConfig::default())
            .map_err(|e| format!("No se pudo iniciar SoftMixer: {e}"))?;
        mixer.set_volume(percent_to_u16(initial_volume));

        let (tx, rx) = mpsc::unbounded_channel();
        let sink_tx = tx.clone();
        let play_generation = Arc::new(AtomicU64::new(0));

        let player_config = PlayerConfig {
            gapless: true,
            ..PlayerConfig::default()
        };
        let player = Player::new(
            player_config,
            session,
            mixer.get_soft_volume(),
            move || Box::new(PipeSink::new(sink_tx)),
        );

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
                            Some(PlayerEvent::Status("Cargando pista...".to_string()))
                        } else {
                            Some(PlayerEvent::Error(
                                "Pista no disponible en Spotify".to_string(),
                            ))
                        }
                    }
                    _ => None,
                };
                if let Some(m) = mapped {
                    if tx.send(m).is_err() {
                        break;
                    }
                }
            }
        });

        Ok(Self {
            player,
            mixer,
            last_preloaded_id: None,
            play_generation,
            events: rx,
        })
    }

    pub fn play_track(&mut self, spotify_id: &str) -> Result<(), String> {
        let uri_str = format!("spotify:track:{spotify_id}");
        let uri = SpotifyUri::from_uri(&uri_str)
            .map_err(|e| format!("URI de pista inválida ({uri_str}): {e}"))?;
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

struct PipeSink {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    backend_name: Option<&'static str>,
    byte_buf: Vec<u8>,
    event_tx: mpsc::UnboundedSender<PlayerEvent>,
}

impl PipeSink {
    fn new(event_tx: mpsc::UnboundedSender<PlayerEvent>) -> Self {
        Self {
            child: None,
            stdin: None,
            backend_name: None,
            byte_buf: Vec::with_capacity(8192),
            event_tx,
        }
    }

    fn spawn_audio_process() -> Result<(&'static str, Child), String> {
        let candidates: &[(&'static str, &[&str])] = &[
            (
                "pw-cat",
                &[
                    "--playback",
                    "--raw",
                    "--rate",
                    "44100",
                    "--channels",
                    "2",
                    "--format",
                    "s16",
                    "--latency",
                    "25ms",
                    "-",
                ],
            ),
            (
                "paplay",
                &[
                    "--raw",
                    "--rate=44100",
                    "--channels=2",
                    "--format=s16le",
                    "--latency-msec=25",
                ],
            ),
            (
                "aplay",
                &["-q", "-f", "S16_LE", "-c", "2", "-r", "44100", "-t", "raw", "-"],
            ),
        ];

        for (bin, args) in candidates {
            if let Ok(child) = Command::new(bin)
                .args(*args)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                return Ok((bin, child));
            }
        }

        Err("No se encontró pw-cat, paplay ni aplay para reproducir audio".to_string())
    }

    fn ensure_started(&mut self) -> SinkResult<()> {
        if self.stdin.is_some() {
            return Ok(());
        }
        let (name, mut child) = Self::spawn_audio_process().map_err(|e| {
            let _ = self.event_tx.send(PlayerEvent::Error(e.clone()));
            SinkError::ConnectionRefused(e)
        })?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| SinkError::NotConnected("stdin no disponible".to_string()))?;
        let _ = self
            .event_tx
            .send(PlayerEvent::Status(format!("Audio activo ({name})")));
        self.backend_name = Some(name);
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
                let s16 = converter.f64_to_s16(&samples);
                self.byte_buf.clear();
                self.byte_buf.reserve(s16.len() * 2);
                for sample in s16 {
                    self.byte_buf.extend_from_slice(&sample.to_le_bytes());
                }
            }
            AudioPacket::Raw(bytes) => {
                self.byte_buf.clear();
                self.byte_buf.extend_from_slice(&bytes);
            }
        }

        let write_res = self
            .stdin
            .as_mut()
            .ok_or_else(|| SinkError::NotConnected("Audio sink cerrado".to_string()))?
            .write_all(&self.byte_buf);

        if write_res.is_err() {
            // Auto-recover once if the audio daemon restarted
            self.shutdown_child();
            self.ensure_started()?;
            self.stdin
                .as_mut()
                .ok_or_else(|| SinkError::NotConnected("Audio sink cerrado".to_string()))?
                .write_all(&self.byte_buf)
                .map_err(|e| {
                    let msg = format!(
                        "Error escribiendo audio ({}): {e}",
                        self.backend_name.unwrap_or("sink")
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
}
