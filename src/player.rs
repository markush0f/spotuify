use std::fs::OpenOptions;
use std::io::Write;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::Arc;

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

use crate::auth::config_dir;

#[derive(Debug, Clone)]
pub enum PlayerEvent {
    Loading,
    Playing { position_ms: u32 },
    Paused { position_ms: u32 },
    EndOfTrack,
    Status(String),
    Error(String),
}

fn log_player(msg: &str) {
    let _ = std::fs::create_dir_all(config_dir());
    if let Ok(mut f) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(config_dir().join("player.log"))
    {
        let _ = writeln!(f, "{msg}");
    }
}

pub struct SpotifyPlayer {
    player: Arc<Player>,
    mixer: SoftMixer,
    pub events: mpsc::UnboundedReceiver<PlayerEvent>,
}

impl SpotifyPlayer {
    pub fn new(session: Session, initial_volume: u8) -> Result<Self, String> {
        log_player("--- SpotifyPlayer::new ---");
        let mixer = SoftMixer::open(MixerConfig::default())
            .map_err(|e| format!("No se pudo iniciar SoftMixer: {e}"))?;
        mixer.set_volume(percent_to_u16(initial_volume));

        let (tx, rx) = mpsc::unbounded_channel();
        let sink_tx = tx.clone();

        let player_config = PlayerConfig::default();
        let player = Player::new(
            player_config,
            session,
            mixer.get_soft_volume(),
            move || Box::new(PipeSink::new(sink_tx)),
        );

        let mut raw_events = player.get_player_event_channel();

        tokio::spawn(async move {
            while let Some(ev) = raw_events.recv().await {
                log_player(&format!("LibrespotEvent: {ev:?}"));
                let mapped = match ev {
                    LibrespotEvent::Loading { .. } => Some(PlayerEvent::Loading),
                    LibrespotEvent::Playing { position_ms, .. } => {
                        Some(PlayerEvent::Playing { position_ms })
                    }
                    LibrespotEvent::Paused { position_ms, .. } => {
                        Some(PlayerEvent::Paused { position_ms })
                    }
                    LibrespotEvent::EndOfTrack { .. } => Some(PlayerEvent::EndOfTrack),
                    LibrespotEvent::Unavailable { .. } => Some(PlayerEvent::Error(
                        "Pista no disponible en Spotify".to_string(),
                    )),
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
            events: rx,
        })
    }

    pub fn play_track(&self, spotify_id: &str) -> Result<(), String> {
        let uri_str = format!("spotify:track:{spotify_id}");
        log_player(&format!("play_track: {uri_str}"));
        let uri = SpotifyUri::from_uri(&uri_str)
            .map_err(|e| format!("URI de pista inválida ({uri_str}): {e}"))?;
        self.player.load(uri, true, 0);
        Ok(())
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
    wrote_first_packet: bool,
    byte_buf: Vec<u8>,
    event_tx: mpsc::UnboundedSender<PlayerEvent>,
}

impl PipeSink {
    fn new(event_tx: mpsc::UnboundedSender<PlayerEvent>) -> Self {
        Self {
            child: None,
            stdin: None,
            backend_name: None,
            wrote_first_packet: false,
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
}

impl Sink for PipeSink {
    fn start(&mut self) -> SinkResult<()> {
        if self.stdin.is_some() {
            return Ok(());
        }
        let (name, mut child) = Self::spawn_audio_process().map_err(|e| {
            log_player(&format!("PipeSink start error: {e}"));
            let _ = self.event_tx.send(PlayerEvent::Error(e.clone()));
            SinkError::ConnectionRefused(e)
        })?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| SinkError::NotConnected("stdin no disponible".to_string()))?;
        log_player(&format!("PipeSink started using {name}"));
        let _ = self
            .event_tx
            .send(PlayerEvent::Status(format!("Audio activo ({name})")));
        self.backend_name = Some(name);
        self.wrote_first_packet = false;
        self.stdin = Some(stdin);
        self.child = Some(child);
        Ok(())
    }

    fn stop(&mut self) -> SinkResult<()> {
        self.stdin.take();
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.wrote_first_packet = false;
        Ok(())
    }

    fn write(&mut self, packet: AudioPacket, converter: &mut Converter) -> SinkResult<()> {
        if self.stdin.is_none() {
            self.start()?;
        }
        let Some(stdin) = self.stdin.as_mut() else {
            return Err(SinkError::NotConnected("Audio sink cerrado".to_string()));
        };

        let res = match packet {
            AudioPacket::Samples(samples) => {
                let s16 = converter.f64_to_s16(&samples);
                self.byte_buf.clear();
                self.byte_buf.reserve(s16.len() * 2);
                for sample in s16 {
                    self.byte_buf.extend_from_slice(&sample.to_le_bytes());
                }
                stdin.write_all(&self.byte_buf)
            }
            AudioPacket::Raw(bytes) => stdin.write_all(&bytes),
        };

        if let Err(e) = res {
            let msg = format!(
                "Error escribiendo audio ({}): {e}",
                self.backend_name.unwrap_or("sink")
            );
            log_player(&msg);
            let _ = self.event_tx.send(PlayerEvent::Error(msg.clone()));
            let _ = self.stop();
            return Err(SinkError::OnWrite(msg));
        }

        if !self.wrote_first_packet {
            self.wrote_first_packet = true;
            log_player("PipeSink wrote first PCM audio packet");
        }
        Ok(())
    }
}

impl Drop for PipeSink {
    fn drop(&mut self) {
        let _ = self.stop();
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
