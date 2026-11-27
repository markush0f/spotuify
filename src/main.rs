mod app;
mod auth;
mod covers;
mod player;
mod player_icons;
mod spotify_api;
mod ui;

use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyEventKind};
use ratatui_image::picker::Picker;
use ratatui_image::protocol::Protocol;
use reqwest::Client;
use tokio::sync::mpsc;

use crate::app::{App, AppAction, Playlist, Track};
use crate::covers::CoverSlot;
use crate::player::{PlayerEvent, SpotifyPlayer};
use crate::spotify_api::SpotifyApi;

enum BackendEvent {
    Username(String),
    Playlists(Vec<Playlist>),
    PlaylistTracks { playlist_idx: usize, tracks: Vec<Track> },
    SearchResults { query: String, tracks: Vec<Track> },
    CoverLoaded { slot: CoverSlot, url: String, protocol: Protocol },
    Status(String),
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--logout") {
        auth::clear_cached_session()?;
        println!("Sesión de Spotuify cerrada y caché eliminada.");
        return Ok(());
    }

    let demo_mode = args.iter().any(|a| a == "--demo");

    if demo_mode {
        run_tui(App::demo(), None, None)?;
        return Ok(());
    }

    let auth_session = auth::authenticate().await?;
    let session = auth_session.session.clone();
    let api = SpotifyApi::new(auth_session.access_token);
    let mut app = App::new_live();
    let player = SpotifyPlayer::new(auth_session.session, app.volume)
        .map_err(|e| format!("Error iniciando motor de audio: {e}"))?;

    let (backend_tx, mut backend_rx) = mpsc::unbounded_channel::<BackendEvent>();

    // Initial background loads: profile + playlists
    {
        let api = api.clone();
        let tx = backend_tx.clone();
        tokio::spawn(async move {
            match api.fetch_me().await {
                Ok(name) => {
                    let _ = tx.send(BackendEvent::Username(name));
                }
                Err(e) => {
                    let _ = tx.send(BackendEvent::Status(e));
                }
            }
            match api.fetch_playlists().await {
                Ok(playlists) => {
                    let _ = tx.send(BackendEvent::Playlists(playlists));
                }
                Err(e) => {
                    let _ = tx.send(BackendEvent::Status(e));
                }
            }
        });
    }

    let mut player = player;
    let cover_http = Client::new();
    ratatui::run(|terminal| {
        // Auto-detect best terminal graphics protocol (Kitty / Sixel / iTerm2 / Halfblocks)
        let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
        app.set_header_icons(player_icons::render_header_icons(&picker));
        let mut last_tick = Instant::now();
        let tick_rate = Duration::from_millis(50);

        loop {
            // Drain backend API responses
            while let Ok(ev) = backend_rx.try_recv() {
                match ev {
                    BackendEvent::Username(name) => app.apply_username(name),
                    BackendEvent::Playlists(playlists) => app.apply_playlists(playlists),
                    BackendEvent::PlaylistTracks {
                        playlist_idx,
                        tracks,
                    } => app.apply_playlist_tracks(playlist_idx, tracks),
                    BackendEvent::SearchResults { query, tracks } => {
                        app.apply_search_results(query, tracks)
                    }
                    BackendEvent::CoverLoaded {
                        slot,
                        url,
                        protocol,
                    } => app.apply_cover(slot, url, protocol),
                    BackendEvent::Status(msg) => app.set_status(msg),
                }
            }

            // Spawn background cover fetches for currently visible playlist / playing track
            for (slot, url) in app.take_cover_requests() {
                let http = cover_http.clone();
                let picker = picker.clone();
                let tx = backend_tx.clone();
                tokio::spawn(async move {
                    if let Ok(protocol) = covers::fetch_and_encode(http, picker, url.clone(), slot).await {
                        let _ = tx.send(BackendEvent::CoverLoaded {
                            slot,
                            url,
                            protocol,
                        });
                    }
                });
            }

            // Drain librespot player events
            while let Ok(pev) = player.events.try_recv() {
                match pev {
                    PlayerEvent::Loading => {
                        app.set_status("Cargando audio...");
                    }
                    PlayerEvent::Playing { position_ms } => {
                        app.is_playing = true;
                        app.elapsed_secs = position_ms as f64 / 1000.0;
                    }
                    PlayerEvent::Paused { position_ms } => {
                        app.is_playing = false;
                        app.elapsed_secs = position_ms as f64 / 1000.0;
                    }
                    PlayerEvent::TimeToPreloadNextTrack => {
                        if let Some(next_id) = app.next_track_spotify_id() {
                            player.preload_track(&next_id);
                        }
                    }
                    PlayerEvent::EndOfTrack => {
                        app.on_end_of_track();
                    }
                    PlayerEvent::Status(msg) => {
                        app.set_status(msg);
                    }
                    PlayerEvent::Error(msg) => {
                        app.set_status(msg);
                    }
                }
            }

            // Dispatch pending user actions to player & Spotify API
            dispatch_actions(&mut app, &mut player, &api, &session, &backend_tx);

            // Ensure crisp vector transport icons are cached for current playback state
            let t_key = app.transport_icon_key();
            if !app.has_transport_icon(t_key) {
                if let Some(proto) =
                    player_icons::render_transport_protocol(&picker, t_key.0, t_key.1, t_key.2)
                {
                    app.set_transport_icon(t_key, proto);
                }
            }

            terminal.draw(|frame| ui::draw(frame, &app))?;

            let timeout = tick_rate.saturating_sub(last_tick.elapsed());
            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        app.on_key(key);
                        if app.should_quit {
                            player.stop();
                            break;
                        }
                    }
                }
            }

            if last_tick.elapsed() >= tick_rate {
                let dt = last_tick.elapsed().as_secs_f64();
                app.tick(dt);
                last_tick = Instant::now();
            }
        }
        Ok::<(), std::io::Error>(())
    })?;

    Ok(())
}

fn dispatch_actions(
    app: &mut App,
    player: &mut SpotifyPlayer,
    api: &SpotifyApi,
    session: &librespot_core::session::Session,
    tx: &mpsc::UnboundedSender<BackendEvent>,
) {
    for action in app.take_actions() {
        match action {
            AppAction::LoadPlaylist {
                playlist_idx,
                spotify_id,
                is_liked,
            } => {
                let api = api.clone();
                let session = session.clone();
                let tx = tx.clone();
                let is_own_playlist = app
                    .playlists
                    .get(playlist_idx)
                    .map(|p| p.owner.eq_ignore_ascii_case(&app.username))
                    .unwrap_or(false);
                tokio::spawn(async move {
                    let res = if is_liked {
                        api.fetch_liked_tracks().await
                    } else if is_own_playlist {
                        match api.fetch_playlist_tracks(&spotify_id).await {
                            Ok(tracks) => Ok(tracks),
                            Err(_) => {
                                spotify_api::fetch_playlist_tracks_via_librespot(
                                    &session,
                                    &api,
                                    &spotify_id,
                                )
                                .await
                            }
                        }
                    } else {
                        spotify_api::fetch_playlist_tracks_via_librespot(
                            &session,
                            &api,
                            &spotify_id,
                        )
                        .await
                    };
                    match res {
                        Ok(tracks) => {
                            let _ = tx.send(BackendEvent::PlaylistTracks {
                                playlist_idx,
                                tracks,
                            });
                        }
                        Err(e) => {
                            let _ = tx.send(BackendEvent::Status(e));
                        }
                    }
                });
            }
            AppAction::PlayTrack { spotify_id } => {
                if let Err(e) = player.play_track(&spotify_id) {
                    app.set_status(e);
                }
            }
            AppAction::Pause => player.pause(),
            AppAction::Resume => player.resume(),
            AppAction::SeekMs(ms) => player.seek_ms(ms),
            AppAction::SetVolume { volume, muted } => player.set_volume(volume, muted),
            AppAction::SetLike { spotify_id, liked } => {
                let api = api.clone();
                let tx = tx.clone();
                tokio::spawn(async move {
                    if let Err(e) = api.set_track_liked(&spotify_id, liked).await {
                        let _ = tx.send(BackendEvent::Status(e));
                    }
                });
            }
            AppAction::SearchGlobal(query) => {
                let api = api.clone();
                let tx = tx.clone();
                tokio::spawn(async move {
                    match api.search_tracks(&query).await {
                        Ok(tracks) => {
                            let _ = tx.send(BackendEvent::SearchResults { query, tracks });
                        }
                        Err(e) => {
                            let _ = tx.send(BackendEvent::Status(e));
                        }
                    }
                });
            }
        }
    }
}

fn run_tui(
    mut app: App,
    _api: Option<SpotifyApi>,
    _player: Option<SpotifyPlayer>,
) -> Result<(), Box<dyn std::error::Error>> {
    ratatui::run(|terminal| {
        let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
        app.set_header_icons(player_icons::render_header_icons(&picker));
        let mut last_tick = Instant::now();
        let tick_rate = Duration::from_millis(250);

        loop {
            app.take_actions();
            // Ensure crisp vector transport icons are cached for current playback state
            let t_key = app.transport_icon_key();
            if !app.has_transport_icon(t_key) {
                if let Some(proto) =
                    player_icons::render_transport_protocol(&picker, t_key.0, t_key.1, t_key.2)
                {
                    app.set_transport_icon(t_key, proto);
                }
            }

            terminal.draw(|frame| ui::draw(frame, &app))?;

            let timeout = tick_rate.saturating_sub(last_tick.elapsed());
            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        app.on_key(key);
                        if app.should_quit {
                            break;
                        }
                    }
                }
            }

            if last_tick.elapsed() >= tick_rate {
                let dt = last_tick.elapsed().as_secs_f64();
                app.tick(dt);
                last_tick = Instant::now();
            }
        }
        Ok::<(), std::io::Error>(())
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Focus;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn press(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn render_to_string(app: &App, width: u16, height: u16) -> String {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| ui::draw(frame, app)).unwrap();
        let buffer = terminal.backend().buffer();
        let mut out = String::new();
        for y in 0..height {
            for x in 0..width {
                out.push_str(buffer[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn renders_full_and_compact_layouts() {
        let mut app = App::demo();
        app.set_header_icons(player_icons::render_header_icons(&Picker::halfblocks()));
        let full = render_to_string(&app, 120, 35);
        assert!(full.contains("Spotuify"));
        assert!(full.contains("Tu biblioteca"));
        assert!(full.contains("Daily Mix 1"));
        assert!(full.contains("Blinding Lights"));
        assert!(full.contains("A continuación"));

        let compact = render_to_string(&app, 80, 24);
        assert!(compact.contains("Daily Mix 1"));
        assert!(!compact.contains("A continuación"));

        let _tiny = render_to_string(&app, 40, 15);
    }

    #[test]
    fn navigates_panels_switches_playlist_and_plays_track() {
        let mut app = App::demo();
        assert_eq!(app.focus, Focus::Tracks);

        app.on_key(press(KeyCode::Tab));
        assert_eq!(app.focus, Focus::Sidebar);
        app.on_key(press(KeyCode::Down));
        app.on_key(press(KeyCode::Enter));
        assert_eq!(app.active_playlist, 2);
        assert_eq!(app.focus, Focus::Tracks);

        app.on_key(press(KeyCode::Char('j')));
        app.on_key(press(KeyCode::Enter));
        assert_eq!(app.playing_track().unwrap().title, "Midnight City");
        assert_eq!(app.elapsed_secs, 0.0);
        assert!(app.is_playing);
        assert!(matches!(
            app.take_actions().last(),
            Some(AppAction::PlayTrack { .. })
        ));
    }

    #[test]
    fn toggles_play_pause_like_search_and_volume() {
        let mut app = App::demo();

        app.on_key(press(KeyCode::Char(' ')));
        assert!(!app.is_playing);
        let before = app.elapsed_secs;
        app.tick(5.0);
        assert_eq!(app.elapsed_secs, before);

        let initial_liked = app.tracks[0].liked;
        app.on_key(press(KeyCode::Char('f')));
        assert_eq!(app.tracks[0].liked, !initial_liked);

        app.on_key(press(KeyCode::Char('/')));
        assert_eq!(app.focus, Focus::Search);
        for c in "dua".chars() {
            app.on_key(press(KeyCode::Char(c)));
        }
        assert_eq!(app.visible_tracks().len(), 1);
        assert_eq!(app.visible_tracks()[0].title, "Levitating");

        app.on_key(press(KeyCode::Esc));
        assert_eq!(app.focus, Focus::Tracks);
        assert!(app.search_query.is_empty());

        app.on_key(press(KeyCode::Char('+')));
        assert_eq!(app.volume, 80);
        app.on_key(press(KeyCode::Char('m')));
        assert!(app.muted);
    }

    #[test]
    fn quits_on_q_and_ctrl_c() {
        let mut app = App::demo();
        app.on_key(press(KeyCode::Char('q')));
        assert!(app.should_quit);

        let mut app2 = App::demo();
        app2.on_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert!(app2.should_quit);
    }
}
