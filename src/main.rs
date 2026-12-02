//! Spotuify entry point and main TUI event loop.
//!
//! Coordinates three concurrent sources without blocking rendering:
//! - Background Spotify Web API & cover-art tasks (`backend_rx`)
//! - Native `librespot` playback events (`player.events`)
//! - Terminal keyboard & mouse input (`crossterm::event`)

mod app;
mod auth;
mod covers;
mod i18n;
mod player;
mod player_icons;
mod spotify_api;
mod ui;
mod update;

use std::time::{Duration, Instant};

use crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEventKind};
use crossterm::execute;
use ratatui_image::picker::Picker;
use ratatui_image::protocol::Protocol;
use reqwest::Client;
use tokio::sync::mpsc;

use crate::app::{AlbumItem, App, AppAction, ArtistItem, Playlist, Track};
use crate::covers::CoverSlot;
use crate::i18n::Language;
use crate::player::{PlayerEvent, SpotifyPlayer};
use crate::spotify_api::SpotifyApi;

/// RAII guard that enables terminal mouse reporting on startup and guarantees
/// it is disabled on exit, even on early error returns.
struct MouseCaptureGuard;

impl MouseCaptureGuard {
    fn enable() -> std::io::Result<Self> {
        execute!(std::io::stdout(), EnableMouseCapture)?;
        Ok(Self)
    }
}

impl Drop for MouseCaptureGuard {
    fn drop(&mut self) {
        let _ = execute!(std::io::stdout(), DisableMouseCapture);
    }
}

enum BackendEvent {
    Username(String),
    Playlists(Vec<Playlist>),
    PlaylistTracks {
        playlist_idx: usize,
        tracks: Vec<Track>,
    },
    SearchResults {
        query: String,
        offset: u32,
        tracks: Vec<Track>,
    },
    ArtistResults {
        query: String,
        offset: u32,
        artists: Vec<ArtistItem>,
    },
    AlbumResults {
        query: String,
        offset: u32,
        albums: Vec<AlbumItem>,
    },
    AlbumTracksLoaded(Vec<Track>),
    ArtistDetailsLoaded {
        tracks: Vec<Track>,
        albums: Vec<AlbumItem>,
    },
    SearchError(String),
    CoverLoaded {
        slot: CoverSlot,
        url: String,
        protocol: Protocol,
    },
    CoverColor {
        url: String,
        color: ratatui::style::Color,
    },
    UpdateAvailable(String),
    Status(String),
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("spotuify {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let lang = Language::resolve(&args);

    if args.iter().any(|a| a == "--logout") {
        auth::clear_cached_session()?;
        println!("{}", lang.t("cli.logout_done"));
        return Ok(());
    }

    let demo_mode = args.iter().any(|a| a == "--demo");

    if demo_mode {
        run_tui(App::demo_with_lang(lang), None, None)?;
        return Ok(());
    }

    let auth_session = auth::authenticate(lang).await?;
    let session = auth_session.session.clone();
    let api = SpotifyApi::new(auth_session.token_manager, lang);
    let mut app = App::new_live_with_lang(lang);
    let player = SpotifyPlayer::new(auth_session.session, app.volume, lang)
        .map_err(|e| lang.tf("player.audio_engine_error", &[("err", &e)]))?;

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

    // Non-blocking check for newer GitHub releases (cached 24h) + disk cover cache pruning
    {
        let tx = backend_tx.clone();
        tokio::spawn(async move {
            let _ = tokio::task::spawn_blocking(|| {
                covers::prune_disk_cache(100 * 1024 * 1024);
            })
            .await;
            if let Some(ver) = update::check_for_update().await {
                let _ = tx.send(BackendEvent::UpdateAvailable(ver));
            }
        });
    }

    let mut player = player;
    let cover_http = Client::builder()
        .connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15))
        .build()
        .unwrap_or_else(|_| Client::new());
    ratatui::run(|terminal| {
        let _mouse_guard = MouseCaptureGuard::enable()?;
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
                    BackendEvent::SearchResults {
                        query,
                        offset,
                        tracks,
                    } => app.apply_search_results(query, offset, tracks),
                    BackendEvent::ArtistResults {
                        query,
                        offset,
                        artists,
                    } => app.apply_artist_results(query, offset, artists),
                    BackendEvent::AlbumResults {
                        query,
                        offset,
                        albums,
                    } => app.apply_album_results(query, offset, albums),
                    BackendEvent::AlbumTracksLoaded(tracks) => app.apply_album_tracks(tracks),
                    BackendEvent::ArtistDetailsLoaded { tracks, albums } => {
                        app.apply_artist_details(tracks, albums)
                    }
                    BackendEvent::SearchError(msg) => app.on_search_error(msg),
                    BackendEvent::CoverLoaded {
                        slot,
                        url,
                        protocol,
                    } => app.apply_cover(slot, url, protocol),
                    BackendEvent::CoverColor { url, color } => app.apply_cover_color(url, color),
                    BackendEvent::UpdateAvailable(ver) => app.update_available = Some(ver),
                    BackendEvent::Status(msg) => app.set_status(msg),
                }
            }

            // Spawn background cover fetches (HD images on native graphics, dominant accent color on Halfblocks)
            let cover_requests = app.take_cover_requests();
            if covers::supports_native_graphics(&picker) {
                for (slot, url) in cover_requests {
                    let http = cover_http.clone();
                    let picker = picker.clone();
                    let tx = backend_tx.clone();
                    tokio::spawn(async move {
                        if let Ok(protocol) =
                            covers::fetch_and_encode(http, picker, url.clone(), slot, lang).await
                        {
                            let _ = tx.send(BackendEvent::CoverLoaded {
                                slot,
                                url,
                                protocol,
                            });
                        }
                    });
                }
            } else {
                for (slot, url) in cover_requests {
                    if slot == CoverSlot::SidebarThumb {
                        continue;
                    }
                    let http = cover_http.clone();
                    let tx = backend_tx.clone();
                    tokio::spawn(async move {
                        if let Ok(color) = covers::fetch_accent_color(http, url.clone(), lang).await
                        {
                            let _ = tx.send(BackendEvent::CoverColor { url, color });
                        }
                    });
                }
            }

            // Drain librespot player events
            while let Ok(pev) = player.events.try_recv() {
                match pev {
                    PlayerEvent::Loading => {
                        app.set_status(app.t("player.loading_audio"));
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
                        app.is_playing = false;
                        app.set_status(msg);
                    }
                }
            }

            // Dispatch pending user actions to player & Spotify API
            dispatch_actions(&mut app, &mut player, &api, &session, &backend_tx);

            // Ensure crisp vector transport icons are cached for current playback state
            let t_key = app.transport_icon_key();
            if !app.has_transport_icon(t_key)
                && let Some(proto) =
                    player_icons::render_transport_protocol(&picker, t_key.0, t_key.1, t_key.2)
            {
                app.set_transport_icon(t_key, proto);
            }

            terminal.draw(|frame| ui::draw(frame, &mut app))?;

            let timeout = tick_rate.saturating_sub(last_tick.elapsed());
            if event::poll(timeout)? {
                match event::read()? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => {
                        app.on_key(key);
                        if app.should_quit {
                            player.stop();
                            break;
                        }
                    }
                    Event::Mouse(mouse) => {
                        app.on_mouse(mouse);
                    }
                    _ => {}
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
            AppAction::SearchGlobal { query, offset } => {
                let api = api.clone();
                let tx = tx.clone();
                tokio::spawn(async move {
                    match api.search_tracks_from(&query, offset).await {
                        Ok(tracks) => {
                            let _ = tx.send(BackendEvent::SearchResults {
                                query,
                                offset,
                                tracks,
                            });
                        }
                        Err(e) => {
                            let _ = tx.send(BackendEvent::SearchError(e));
                        }
                    }
                });
            }
            AppAction::SearchArtists { query, offset } => {
                let api = api.clone();
                let tx = tx.clone();
                tokio::spawn(async move {
                    match api.search_artists_from(&query, offset).await {
                        Ok(artists) => {
                            let _ = tx.send(BackendEvent::ArtistResults {
                                query,
                                offset,
                                artists,
                            });
                        }
                        Err(e) => {
                            let _ = tx.send(BackendEvent::SearchError(e));
                        }
                    }
                });
            }
            AppAction::SearchAlbums { query, offset } => {
                let api = api.clone();
                let tx = tx.clone();
                tokio::spawn(async move {
                    match api.search_albums_from(&query, offset).await {
                        Ok(albums) => {
                            let _ = tx.send(BackendEvent::AlbumResults {
                                query,
                                offset,
                                albums,
                            });
                        }
                        Err(e) => {
                            let _ = tx.send(BackendEvent::SearchError(e));
                        }
                    }
                });
            }
            AppAction::LoadAlbum {
                spotify_id,
                name,
                year,
                cover_url,
            } => {
                let api = api.clone();
                let tx = tx.clone();
                tokio::spawn(async move {
                    match api
                        .fetch_album_tracks(&spotify_id, &name, &year, cover_url)
                        .await
                    {
                        Ok(tracks) => {
                            let _ = tx.send(BackendEvent::AlbumTracksLoaded(tracks));
                        }
                        Err(e) => {
                            let _ = tx.send(BackendEvent::SearchError(e));
                        }
                    }
                });
            }
            AppAction::LoadArtist { spotify_id, name } => {
                let api = api.clone();
                let tx = tx.clone();
                tokio::spawn(async move {
                    match api.fetch_artist_details(&spotify_id, &name).await {
                        Ok((tracks, albums)) => {
                            let _ = tx.send(BackendEvent::ArtistDetailsLoaded { tracks, albums });
                        }
                        Err(e) => {
                            let _ = tx.send(BackendEvent::SearchError(e));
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
        let _mouse_guard = MouseCaptureGuard::enable()?;
        let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
        app.set_header_icons(player_icons::render_header_icons(&picker));
        let mut last_tick = Instant::now();
        let tick_rate = Duration::from_millis(250);

        loop {
            app.take_actions();
            // Load embedded copyright-free demo covers (or dominant colors on Halfblocks)
            for (slot, url) in app.take_cover_requests() {
                if let Some(protocol) = covers::encode_embedded_demo(&picker, &url, slot) {
                    app.apply_cover(slot, url, protocol);
                } else if slot != CoverSlot::SidebarThumb
                    && let Some(color) = covers::extract_embedded_demo_color(&url)
                {
                    app.apply_cover_color(url, color);
                }
            }
            // Ensure crisp vector transport icons are cached for current playback state
            let t_key = app.transport_icon_key();
            if !app.has_transport_icon(t_key)
                && let Some(proto) =
                    player_icons::render_transport_protocol(&picker, t_key.0, t_key.1, t_key.2)
            {
                app.set_transport_icon(t_key, proto);
            }

            terminal.draw(|frame| ui::draw(frame, &mut app))?;

            let timeout = tick_rate.saturating_sub(last_tick.elapsed());
            if event::poll(timeout)? {
                match event::read()? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => {
                        app.on_key(key);
                        if app.should_quit {
                            break;
                        }
                    }
                    Event::Mouse(mouse) => {
                        app.on_mouse(mouse);
                    }
                    _ => {}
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
    use crossterm::event::{
        KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    };
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn press(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn click(col: u16, row: u16) -> MouseEvent {
        MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: col,
            row,
            modifiers: KeyModifiers::NONE,
        }
    }

    fn render_to_string(app: &mut App, width: u16, height: u16) -> String {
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
        let full = render_to_string(&mut app, 120, 35);
        assert!(full.contains("SPOTUIFY"));
        assert!(full.contains("Your Library"));
        assert!(full.contains("Daily Mix 1"));
        assert!(full.contains("Blinding Lights"));
        assert!(full.contains("Up Next"));

        let compact = render_to_string(&mut app, 80, 24);
        assert!(compact.contains("Daily Mix 1"));
        assert!(!compact.contains("Up Next"));

        let phone = render_to_string(&mut app, 40, 24);
        assert!(phone.contains("As It Was"), "{phone}");
        assert!(phone.contains("Your Library"), "{phone}");
        assert!(!phone.contains("After Hours"), "{phone}");
        let bar = app.hit_map.library_toggle.expect("library toggle");
        app.on_mouse(click(bar.x, bar.y));
        assert_eq!(app.focus, Focus::Sidebar);
        let lib = render_to_string(&mut app, 40, 24);
        assert!(lib.contains("Daily Mix 1"), "{lib}");
        app.on_mouse(click(
            app.hit_map.library_toggle.expect("library toggle").x,
            app.hit_map.library_toggle.expect("library toggle").y,
        ));
        assert_eq!(app.focus, Focus::Tracks);

        let short = render_to_string(&mut app, 100, 14);
        assert!(short.contains("As It Was"), "{short}");
        assert!(full.contains("After Hours"));
        assert!(app.tracks.len() >= 80, "demo catalog {}", app.tracks.len());
        assert!(
            app.playlists.len() >= 20,
            "demo playlists {}",
            app.playlists.len()
        );
        assert!(app.playlists[1].track_ids.len() >= 24);
        assert_eq!(app.playlists[1].track_ids[0], 0);
        assert_eq!(app.playlists[2].track_ids[1], 7);
    }

    #[test]
    fn renders_spanish_when_selected() {
        let mut app = App::demo_with_lang(Language::Es);
        app.set_header_icons(player_icons::render_header_icons(&Picker::halfblocks()));
        let full = render_to_string(&mut app, 120, 35);
        assert!(full.contains("Tu biblioteca"));
        assert!(full.contains("A continuación"));
        assert_eq!(app.playlists[0].name, "Canciones que te gustan");
        assert!(full.contains("Canciones que"));
        assert!(full.contains("¿Qué quieres reproducir?"));
        assert!(full.contains("Pausar"));
        assert!(full.contains("Salir"));

        app.on_key(press(KeyCode::Char('/')));
        for c in "weeknd".chars() {
            app.on_key(press(KeyCode::Char(c)));
        }
        app.on_key(press(KeyCode::Enter));
        app.on_key(press(KeyCode::Char('2')));
        let search_out = render_to_string(&mut app, 120, 35);
        assert!(search_out.contains("Artistas"));

        app.open_artist(0);
        let detail_out = render_to_string(&mut app, 120, 35);
        assert!(detail_out.contains("ARTISTA"));
        assert!(detail_out.contains("Volver"));
    }

    #[test]
    fn supports_mouse_clicks_scrubbing_and_scrolling() {
        let mut app = App::demo();
        let picker = Picker::halfblocks();
        app.set_header_icons(player_icons::render_header_icons(&picker));
        let _ = render_to_string(&mut app, 120, 35);

        // Click search box -> focuses Search
        let sb = app.hit_map.search_box.unwrap();
        app.on_mouse(click(sb.x + 2, sb.y + 1));
        assert_eq!(app.focus, Focus::Search);

        // Click Home -> exits Search and restores Tracks focus
        let home = app.hit_map.home_btn.unwrap();
        app.on_mouse(click(home.x + 1, home.y + 1));
        assert_eq!(app.focus, Focus::Tracks);

        // Click 3rd playlist card in sidebar -> switches active playlist
        let (card, p_idx) = app.hit_map.playlist_cards[2];
        app.on_mouse(click(card.x + 2, card.y));
        assert_eq!(app.active_playlist, p_idx);

        // Re-render to refresh hit rects for new playlist
        let _ = render_to_string(&mut app, 120, 35);

        // Click play/pause in player bar -> toggles playback
        let was_playing = app.is_playing;
        let play_r = app.hit_map.transport_play.unwrap();
        app.on_mouse(click(play_r.x + 1, play_r.y));
        assert_eq!(app.is_playing, !was_playing);

        // Click midpoint of progress scrubber -> seeks to ~50%
        let scrub = app.hit_map.scrubber_bar.unwrap();
        app.on_mouse(click(scrub.x + scrub.width / 2, scrub.y));
        let dur = app.playing_track().unwrap().duration_secs as f64;
        assert!((app.elapsed_secs - dur * 0.5).abs() < 3.0);

        // Click volume slider -> updates volume
        let vol = app.hit_map.volume_slider.unwrap();
        app.on_mouse(click(vol.x, vol.y));
        assert_eq!(app.volume, 0);
        app.on_mouse(click(vol.x + vol.width - 1, vol.y));
        assert_eq!(app.volume, 100);

        // Click mute badge -> toggles mute
        let mute_r = app.hit_map.volume_mute.unwrap();
        app.on_mouse(click(mute_r.x + 1, mute_r.y));
        assert!(app.muted);

        // Scroll down over track list -> advances selected_track_row
        let tr = app.hit_map.tracks_area.unwrap();
        app.on_mouse(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: tr.x + 2,
            row: tr.y + 3,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(app.selected_track_row, 1);
    }

    #[test]
    fn searches_artists_and_albums_and_opens_detail_views() {
        let mut app = App::demo();
        app.on_key(press(KeyCode::Char('/')));
        for c in "weeknd".chars() {
            app.on_key(press(KeyCode::Char(c)));
        }
        app.on_key(press(KeyCode::Enter));
        let _ = render_to_string(&mut app, 120, 35);

        // Switch to Artists tab (2) and open first artist
        app.on_key(press(KeyCode::Char('2')));
        assert!(!app.search_artists.is_empty());
        let out = render_to_string(&mut app, 120, 35);
        assert!(out.contains("Artists"));
        assert!(out.contains("The Weeknd"));

        app.open_artist(0);
        assert!(app.detail_view.is_some());
        let detail_out = render_to_string(&mut app, 120, 35);
        assert!(detail_out.contains("ARTIST"));
        assert!(detail_out.contains("Back"));

        // Switch to Artist's Albums tab and open first album
        app.detail_show_albums = true;
        assert!(!app.visible_albums().is_empty());
        app.open_album(0);
        let album_out = render_to_string(&mut app, 120, 35);
        assert!(album_out.contains("ALBUM"));

        // Esc returns from detail view back to search
        app.on_key(press(KeyCode::Esc));
        assert!(app.detail_view.is_none());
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

    #[test]
    fn banner_play_and_next_track_work_in_detail_view() {
        let mut app = App::demo();
        app.on_key(press(KeyCode::Char('/')));
        for c in "dua".chars() {
            app.on_key(press(KeyCode::Char(c)));
        }
        app.on_key(press(KeyCode::Enter));
        app.on_key(press(KeyCode::Char('2')));
        app.open_artist(0);
        assert!(app.detail_view.is_some());

        let first_detail_id = app.visible_tracks()[0].id;
        assert_ne!(app.playing_track_id, Some(first_detail_id));

        let _ = render_to_string(&mut app, 120, 35);
        let btn = app.hit_map.banner_play_btn.expect("banner play button");
        app.on_mouse(click(btn.x + 1, btn.y));
        assert_eq!(app.playing_track_id, Some(first_detail_id));
        assert!(app.is_playing);
        assert_eq!(
            app.playing_context_label().as_deref(),
            Some(app.detail_view.as_ref().unwrap().title.as_str())
        );

        if app.visible_tracks().len() > 1 {
            let second_detail_id = app.visible_tracks()[1].id;
            app.next_track();
            assert_eq!(app.playing_track_id, Some(second_detail_id));
        }
    }
}
