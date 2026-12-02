//! Offline `--demo` seed data (playlists, tracks, and local artist/album search).

use std::collections::{HashMap, HashSet};

use ratatui::style::Color;
use ratatui::widgets::TableState;

use crate::i18n::Language;

use super::{
    AlbumItem, App, ArtistItem, Focus, Playlist, SPOTIFY_GREEN, SearchTab, Track, UiHitMap,
};

impl App {
    #[cfg(test)]
    pub fn demo() -> Self {
        Self::demo_with_lang(Language::En)
    }

    pub fn demo_with_lang(lang: Language) -> Self {
        let mut app = Self {
            lang,
            demo_mode: true,
            username: "Demo".to_string(),
            status_message: Some(lang.t("demo.status").to_string()),
            update_available: None,
            focus: Focus::Tracks,
            playlists: vec![],
            tracks: vec![],
            track_index_by_spotify_id: HashMap::new(),
            selected_playlist: 1,
            active_playlist: 1,
            selected_track_row: 0,
            playing_track_id: Some(0),
            playing_playlist: 1,
            is_playing: true,
            elapsed_secs: 84.0,
            shuffle: true,
            repeat: false,
            volume: 70,
            muted: false,
            search_query: String::new(),
            search_tab: SearchTab::Tracks,
            search_results_ids: None,
            search_artists: vec![],
            search_albums: vec![],
            selected_result_row: 0,
            detail_view: None,
            detail_show_albums: false,
            search_debounce_secs: None,
            last_dispatched_search: String::new(),
            last_artists_query: String::new(),
            last_albums_query: String::new(),
            search_next_offset: 0,
            search_has_more: false,
            search_loading_more: false,
            artists_next_offset: 0,
            artists_has_more: false,
            artists_loading_more: false,
            albums_next_offset: 0,
            albums_has_more: false,
            albums_loading_more: false,
            should_quit: false,
            pending_actions: vec![],
            banner_covers: HashMap::new(),
            now_playing_covers: HashMap::new(),
            sidebar_covers: HashMap::new(),
            player_covers: HashMap::new(),
            cover_colors: HashMap::new(),
            transport_icons: HashMap::new(),
            header_icons: None,
            requested_covers: HashSet::new(),
            hit_map: UiHitMap::default(),
            track_table_state: TableState::default(),
        };

        let demo_tracks = vec![
            (
                "demo0",
                "Blinding Lights",
                "The Weeknd",
                "After Hours",
                "2020",
                200,
                true,
            ),
            (
                "demo1",
                "As It Was",
                "Harry Styles",
                "Harry's House",
                "2022",
                167,
                true,
            ),
            (
                "demo2",
                "Levitating",
                "Dua Lipa",
                "Future Nostalgia",
                "2020",
                203,
                false,
            ),
            (
                "demo3",
                "Starboy",
                "The Weeknd, Daft Punk",
                "Starboy",
                "2016",
                230,
                true,
            ),
            (
                "demo4",
                "Heat Waves",
                "Glass Animals",
                "Dreamland",
                "2020",
                238,
                false,
            ),
            (
                "demo5",
                "Instant Crush",
                "Daft Punk, Julian Casablancas",
                "Random Access Memories",
                "2013",
                337,
                true,
            ),
            (
                "demo6",
                "Save Your Tears",
                "The Weeknd",
                "After Hours",
                "2020",
                215,
                false,
            ),
            (
                "demo7",
                "Midnight City",
                "M83",
                "Hurry Up, We're Dreaming",
                "2011",
                243,
                true,
            ),
            (
                "demo8",
                "Do I Wanna Know?",
                "Arctic Monkeys",
                "AM",
                "2013",
                272,
                true,
            ),
            (
                "demo9",
                "Nightcall",
                "Kavinsky",
                "OutRun",
                "2010",
                258,
                false,
            ),
            ("demo10", "Resonance", "HOME", "Odyssey", "2014", 212, true),
            (
                "demo11",
                "Dreams",
                "Fleetwood Mac",
                "Rumours",
                "1977",
                257,
                false,
            ),
        ];

        for (idx, (sid, title, artist, album, year, duration_secs, liked)) in
            demo_tracks.into_iter().enumerate()
        {
            app.upsert_track(Track {
                id: 0,
                spotify_id: sid.to_string(),
                title: title.to_string(),
                artist: artist.to_string(),
                album: album.to_string(),
                year: year.to_string(),
                duration_secs,
                liked,
                cover_url: Some(format!("demo://cover_{idx}")),
            });
        }

        app.playlists = vec![
            Playlist {
                spotify_id: "liked".to_string(),
                icon: "♥".to_string(),
                name: lang.t("library.liked_songs_name").to_string(),
                description: lang.t("demo.liked_desc").to_string(),
                owner: "Demo".to_string(),
                accent: Color::Rgb(118, 92, 232),
                cover_url: None,
                is_liked_collection: true,
                total_tracks: 7,
                tracks_loaded: true,
                track_ids: vec![],
            },
            Playlist {
                spotify_id: "daily1".to_string(),
                icon: "♫".to_string(),
                name: "Daily Mix 1".to_string(),
                description: lang.t("demo.daily1_desc").to_string(),
                owner: "Spotify".to_string(),
                accent: SPOTIFY_GREEN,
                cover_url: Some("demo://cover_0".to_string()),
                is_liked_collection: false,
                total_tracks: 8,
                tracks_loaded: true,
                track_ids: vec![0, 1, 2, 3, 4, 5, 6, 7],
            },
            Playlist {
                spotify_id: "coding".to_string(),
                icon: "♫".to_string(),
                name: "Coding Focus".to_string(),
                description: lang.t("demo.coding_desc").to_string(),
                owner: "Demo".to_string(),
                accent: Color::Rgb(78, 168, 222),
                cover_url: Some("demo://cover_5".to_string()),
                is_liked_collection: false,
                total_tracks: 5,
                tracks_loaded: true,
                track_ids: vec![5, 7, 9, 10, 0],
            },
            Playlist {
                spotify_id: "discover".to_string(),
                icon: "♫".to_string(),
                name: "Discover Weekly".to_string(),
                description: lang.t("demo.discover_desc").to_string(),
                owner: "Spotify".to_string(),
                accent: Color::Rgb(224, 122, 95),
                cover_url: Some("demo://cover_4".to_string()),
                is_liked_collection: false,
                total_tracks: 5,
                tracks_loaded: true,
                track_ids: vec![4, 8, 9, 10, 11],
            },
            Playlist {
                spotify_id: "rock".to_string(),
                icon: "♫".to_string(),
                name: "Rock Classics".to_string(),
                description: lang.t("demo.rock_desc").to_string(),
                owner: "Spotify".to_string(),
                accent: Color::Rgb(231, 111, 81),
                cover_url: Some("demo://cover_8".to_string()),
                is_liked_collection: false,
                total_tracks: 4,
                tracks_loaded: true,
                track_ids: vec![8, 11, 5, 7],
            },
            Playlist {
                spotify_id: "night".to_string(),
                icon: "♫".to_string(),
                name: "Night Drive".to_string(),
                description: lang.t("demo.night_desc").to_string(),
                owner: "Demo".to_string(),
                accent: Color::Rgb(155, 93, 229),
                cover_url: Some("demo://cover_9".to_string()),
                is_liked_collection: false,
                total_tracks: 6,
                tracks_loaded: true,
                track_ids: vec![0, 3, 6, 7, 9, 10],
            },
        ];

        seed_demo_library(&mut app);
        app
    }

    pub(super) fn populate_demo_search_tab(&mut self, query: &str, tab: SearchTab) {
        let q = query.to_lowercase();
        match tab {
            SearchTab::Tracks => {}
            SearchTab::Artists => {
                let mut seen = HashSet::new();
                self.search_artists = self
                    .tracks
                    .iter()
                    .filter(|t| {
                        t.artist.to_lowercase().contains(&q) || t.title.to_lowercase().contains(&q)
                    })
                    .filter(|t| seen.insert(t.artist.clone()))
                    .map(|t| ArtistItem {
                        spotify_id: format!("demo_artist_{}", t.id),
                        name: t.artist.clone(),
                        genres: "Demo".to_string(),
                        cover_url: t.cover_url.clone(),
                    })
                    .collect();
            }
            SearchTab::Albums => {
                let mut seen = HashSet::new();
                self.search_albums = self
                    .tracks
                    .iter()
                    .filter(|t| {
                        t.album.to_lowercase().contains(&q)
                            || t.artist.to_lowercase().contains(&q)
                            || t.title.to_lowercase().contains(&q)
                    })
                    .filter(|t| seen.insert(t.album.clone()))
                    .map(|t| {
                        let count = self.tracks.iter().filter(|x| x.album == t.album).count();
                        AlbumItem {
                            spotify_id: format!("demo_album_{}", t.id),
                            name: t.album.clone(),
                            artist: t.artist.clone(),
                            year: t.year.clone(),
                            total_tracks: count,
                            cover_url: t.cover_url.clone(),
                        }
                    })
                    .collect();
            }
        }
    }
}

fn seed_demo_library(app: &mut App) {
    let mut tags = vec!['p', 'p', 'p', 'p', 'i', 'e', 'p', 'e', 'r', 'e', 'e', 'r'];
    for (i, &(title, artist, album, year, dur, liked, tag)) in EXTRA_TRACKS.iter().enumerate() {
        let cover = (i + 1) % 12;
        app.upsert_track(Track {
            id: 0,
            spotify_id: format!("extra{i}"),
            title: title.to_string(),
            artist: artist.to_string(),
            album: album.to_string(),
            year: year.to_string(),
            duration_secs: dur,
            liked,
            cover_url: Some(format!("demo://cover_{cover}")),
        });
        tags.push(tag);
    }

    let pop = pool(&tags, &['p']);
    let rock = pool(&tags, &['r']);
    let electronic = pool(&tags, &['e']);
    let hiphop = pool(&tags, &['h']);
    let latin = pool(&tags, &['l']);
    let rnb = pool(&tags, &['b']);
    let indie = pool(&tags, &['i']);
    let jazz = pool(&tags, &['j']);
    let eighties = pool(&tags, &['a']);
    let focus = pool(&tags, &['f']);
    let all: Vec<usize> = (0..app.tracks.len()).collect();

    grow(app, 1, &pop, 32);
    grow(app, 2, &merge(&electronic, &focus), 24);
    grow(app, 3, &merge(&indie, &pop), 28);
    grow(app, 4, &rock, 22);
    grow(app, 5, &electronic, 22);

    let mixes = [
        ("mix2", "Daily Mix 2", "Spotify", take(&pop, 4, 26)),
        (
            "mix3",
            "Daily Mix 3",
            "Spotify",
            take(&merge(&rnb, &pop), 2, 24),
        ),
        ("rap", "RapCaviar", "Spotify", take(&hiphop, 0, 18)),
        ("latin", "Viva Latino", "Spotify", take(&latin, 0, 16)),
        (
            "chill",
            "Chill Hits",
            "Spotify",
            take(&merge(&rnb, &indie), 0, 18),
        ),
        ("indie", "Indie Mix", "Demo", take(&indie, 0, 16)),
        ("80s", "80s Hits", "Spotify", take(&eighties, 0, 14)),
        ("jazz", "Jazz Vibes", "Demo", take(&jazz, 0, 12)),
        ("lofi", "Lo-Fi Beats", "Demo", take(&focus, 0, 14)),
        (
            "beast",
            "Beast Mode",
            "Spotify",
            take(&merge(&hiphop, &electronic), 1, 22),
        ),
        ("repeat", "On Repeat", "Demo", liked_ids(app, 30)),
        (
            "house",
            "House Party",
            "Demo",
            take(&merge(&electronic, &pop), 3, 20),
        ),
        ("acoustic", "Acoustic Morning", "Demo", take(&indie, 1, 14)),
        ("rnb", "R&B Nights", "Spotify", take(&rnb, 0, 16)),
        (
            "road",
            "Road Trip",
            "Demo",
            take(&merge(&rock, &pop), 0, 22),
        ),
        (
            "throwback",
            "Throwback Thursday",
            "Spotify",
            take(&merge(&eighties, &rock), 0, 16),
        ),
        (
            "deep",
            "Deep Focus",
            "Demo",
            take(&merge(&focus, &electronic), 0, 18),
        ),
        (
            "summer",
            "Summer Rewind",
            "Spotify",
            take(&merge(&pop, &latin), 1, 20),
        ),
        ("cuts", "Deep Cuts", "Demo", take(&all, 5, 30)),
    ];
    for (n, (id, name, owner, ids)) in mixes.into_iter().enumerate() {
        push_mix(app, id, name, owner, accent(n), ids);
    }

    let liked_n = app.tracks.iter().filter(|t| t.liked).count();
    app.playlists[0].total_tracks = liked_n;
}

fn pool(tags: &[char], want: &[char]) -> Vec<usize> {
    tags.iter()
        .enumerate()
        .filter(|(_, tag)| want.contains(tag))
        .map(|(id, _)| id)
        .collect()
}

fn merge(a: &[usize], b: &[usize]) -> Vec<usize> {
    let mut out = a.to_vec();
    for id in b {
        if !out.contains(id) {
            out.push(*id);
        }
    }
    out
}

fn take(ids: &[usize], start: usize, n: usize) -> Vec<usize> {
    if ids.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for i in 0..ids.len() {
        if out.len() == n {
            break;
        }
        let id = ids[(start + i) % ids.len()];
        if !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

fn grow(app: &mut App, idx: usize, extra: &[usize], target: usize) {
    let ids = &mut app.playlists[idx].track_ids;
    for id in extra {
        if ids.len() >= target {
            break;
        }
        if !ids.contains(id) {
            ids.push(*id);
        }
    }
    let n = app.playlists[idx].track_ids.len();
    app.playlists[idx].total_tracks = n;
}

fn liked_ids(app: &App, n: usize) -> Vec<usize> {
    app.tracks
        .iter()
        .filter(|t| t.liked)
        .take(n)
        .map(|t| t.id)
        .collect()
}

fn accent(n: usize) -> Color {
    const COLORS: [(u8, u8, u8); 8] = [
        (29, 185, 84),
        (78, 168, 222),
        (224, 122, 95),
        (231, 111, 81),
        (155, 93, 229),
        (255, 196, 54),
        (232, 93, 140),
        (86, 196, 168),
    ];
    let (r, g, b) = COLORS[n % COLORS.len()];
    Color::Rgb(r, g, b)
}

fn push_mix(app: &mut App, id: &str, name: &str, owner: &str, accent: Color, ids: Vec<usize>) {
    let description = artist_blurb(app, &ids);
    let cover_url = ids.first().map(|i| format!("demo://cover_{}", i % 12));
    app.playlists.push(Playlist {
        spotify_id: id.to_string(),
        icon: "♫".to_string(),
        name: name.to_string(),
        description,
        owner: owner.to_string(),
        accent,
        cover_url,
        is_liked_collection: false,
        total_tracks: ids.len(),
        tracks_loaded: true,
        track_ids: ids,
    });
}

fn artist_blurb(app: &App, ids: &[usize]) -> String {
    let mut seen = Vec::new();
    for id in ids {
        let artist = app.tracks[*id]
            .artist
            .split(',')
            .next()
            .unwrap_or("")
            .trim();
        if !artist.is_empty() && !seen.iter().any(|s: &String| s == artist) {
            seen.push(artist.to_string());
        }
        if seen.len() == 3 {
            break;
        }
    }
    seen.join(", ")
}

/// Extra demo catalog. Covers repeat on purpose (`demo://cover_0`..`11`).
const EXTRA_TRACKS: &[(&str, &str, &str, &str, u64, bool, char)] = &[
    ("good 4 u", "Olivia Rodrigo", "SOUR", "2021", 178, true, 'p'),
    (
        "drivers license",
        "Olivia Rodrigo",
        "SOUR",
        "2021",
        242,
        true,
        'p',
    ),
    ("vampire", "Olivia Rodrigo", "GUTS", "2023", 219, false, 'p'),
    (
        "Anti-Hero",
        "Taylor Swift",
        "Midnights",
        "2022",
        201,
        true,
        'p',
    ),
    (
        "Cruel Summer",
        "Taylor Swift",
        "Lover",
        "2019",
        178,
        true,
        'p',
    ),
    (
        "Shake It Off",
        "Taylor Swift",
        "1989",
        "2014",
        219,
        false,
        'p',
    ),
    (
        "Flowers",
        "Miley Cyrus",
        "Endless Summer Vacation",
        "2023",
        200,
        true,
        'p',
    ),
    (
        "Watermelon Sugar",
        "Harry Styles",
        "Fine Line",
        "2019",
        174,
        true,
        'p',
    ),
    (
        "Adore You",
        "Harry Styles",
        "Fine Line",
        "2019",
        207,
        false,
        'p',
    ),
    (
        "Peaches",
        "Justin Bieber",
        "Justice",
        "2021",
        198,
        false,
        'p',
    ),
    ("Easy On Me", "Adele", "30", "2021", 225, true, 'p'),
    ("Rolling in the Deep", "Adele", "21", "2011", 228, true, 'p'),
    ("Someone Like You", "Adele", "21", "2011", 285, false, 'p'),
    (
        "bad guy",
        "Billie Eilish",
        "WHEN WE ALL FALL ASLEEP",
        "2019",
        194,
        true,
        'p',
    ),
    (
        "Happier Than Ever",
        "Billie Eilish",
        "Happier Than Ever",
        "2021",
        298,
        false,
        'p',
    ),
    (
        "Shape of You",
        "Ed Sheeran",
        "Divide",
        "2017",
        234,
        true,
        'p',
    ),
    ("Shivers", "Ed Sheeran", "=", "2021", 207, false, 'p'),
    (
        "Uptown Funk",
        "Mark Ronson",
        "Uptown Special",
        "2014",
        270,
        true,
        'p',
    ),
    (
        "Happy",
        "Pharrell Williams",
        "G I R L",
        "2013",
        233,
        true,
        'p',
    ),
    (
        "Seven Nation Army",
        "The White Stripes",
        "Elephant",
        "2003",
        232,
        true,
        'r',
    ),
    (
        "Mr. Brightside",
        "The Killers",
        "Hot Fuss",
        "2004",
        222,
        true,
        'r',
    ),
    (
        "Somebody Told Me",
        "The Killers",
        "Hot Fuss",
        "2004",
        197,
        false,
        'r',
    ),
    (
        "Take Me Out",
        "Franz Ferdinand",
        "Franz Ferdinand",
        "2004",
        237,
        false,
        'r',
    ),
    (
        "Boulevard of Broken Dreams",
        "Green Day",
        "American Idiot",
        "2004",
        260,
        true,
        'r',
    ),
    (
        "American Idiot",
        "Green Day",
        "American Idiot",
        "2004",
        174,
        false,
        'r',
    ),
    (
        "Smells Like Teen Spirit",
        "Nirvana",
        "Nevermind",
        "1991",
        301,
        true,
        'r',
    ),
    (
        "Come As You Are",
        "Nirvana",
        "Nevermind",
        "1991",
        219,
        false,
        'r',
    ),
    (
        "Wonderwall",
        "Oasis",
        "Morning Glory",
        "1995",
        258,
        true,
        'r',
    ),
    (
        "Dont Look Back in Anger",
        "Oasis",
        "Morning Glory",
        "1995",
        288,
        false,
        'r',
    ),
    (
        "Californication",
        "Red Hot Chili Peppers",
        "Californication",
        "1999",
        321,
        true,
        'r',
    ),
    (
        "Scar Tissue",
        "Red Hot Chili Peppers",
        "Californication",
        "1999",
        215,
        false,
        'r',
    ),
    (
        "Everlong",
        "Foo Fighters",
        "The Colour and the Shape",
        "1997",
        250,
        true,
        'r',
    ),
    (
        "The Pretender",
        "Foo Fighters",
        "Echoes, Silence, Patience & Grace",
        "2007",
        269,
        false,
        'r',
    ),
    (
        "Back in Black",
        "AC/DC",
        "Back in Black",
        "1980",
        255,
        true,
        'r',
    ),
    (
        "Sweet Child O Mine",
        "Guns N Roses",
        "Appetite for Destruction",
        "1987",
        356,
        true,
        'r',
    ),
    (
        "One More Time",
        "Daft Punk",
        "Discovery",
        "2000",
        320,
        true,
        'e',
    ),
    (
        "Digital Love",
        "Daft Punk",
        "Discovery",
        "2001",
        301,
        false,
        'e',
    ),
    (
        "Get Lucky",
        "Daft Punk",
        "Random Access Memories",
        "2013",
        369,
        true,
        'e',
    ),
    (
        "Around the World",
        "Daft Punk",
        "Homework",
        "1997",
        429,
        false,
        'e',
    ),
    (
        "Strobe",
        "deadmau5",
        "For Lack of a Better Name",
        "2009",
        637,
        true,
        'e',
    ),
    (
        "Ghosts n Stuff",
        "deadmau5",
        "For Lack of a Better Name",
        "2009",
        361,
        false,
        'e',
    ),
    (
        "Titanium",
        "David Guetta",
        "Nothing but the Beat",
        "2011",
        245,
        true,
        'e',
    ),
    ("Levels", "Avicii", "Levels", "2011", 202, true, 'e'),
    ("Wake Me Up", "Avicii", "True", "2013", 249, true, 'e'),
    (
        "Lean On",
        "Major Lazer",
        "Peace Is the Mission",
        "2015",
        176,
        false,
        'e',
    ),
    (
        "Kids",
        "MGMT",
        "Oracular Spectacular",
        "2007",
        303,
        true,
        'e',
    ),
    (
        "Electric Feel",
        "MGMT",
        "Oracular Spectacular",
        "2007",
        229,
        false,
        'e',
    ),
    ("HUMBLE.", "Kendrick Lamar", "DAMN.", "2017", 177, true, 'h'),
    ("DNA.", "Kendrick Lamar", "DAMN.", "2017", 185, false, 'h'),
    (
        "Alright",
        "Kendrick Lamar",
        "To Pimp a Butterfly",
        "2015",
        219,
        true,
        'h',
    ),
    (
        "SICKO MODE",
        "Travis Scott",
        "ASTROWORLD",
        "2018",
        312,
        true,
        'h',
    ),
    (
        "goosebumps",
        "Travis Scott",
        "Birds in the Trap",
        "2016",
        243,
        false,
        'h',
    ),
    ("Gods Plan", "Drake", "Scorpion", "2018", 198, true, 'h'),
    ("One Dance", "Drake", "Views", "2016", 173, false, 'h'),
    ("Hotline Bling", "Drake", "Views", "2016", 267, false, 'h'),
    ("Lose Yourself", "Eminem", "8 Mile", "2002", 326, true, 'h'),
    (
        "Without Me",
        "Eminem",
        "The Eminem Show",
        "2002",
        290,
        false,
        'h',
    ),
    (
        "In Da Club",
        "50 Cent",
        "Get Rich or Die Tryin",
        "2003",
        193,
        true,
        'h',
    ),
    (
        "Stronger",
        "Kanye West",
        "Graduation",
        "2007",
        312,
        true,
        'h',
    ),
    (
        "Gold Digger",
        "Kanye West",
        "Late Registration",
        "2005",
        208,
        false,
        'h',
    ),
    (
        "Juicy",
        "The Notorious B.I.G.",
        "Ready to Die",
        "1994",
        302,
        true,
        'h',
    ),
    (
        "N.Y. State of Mind",
        "Nas",
        "Illmatic",
        "1994",
        294,
        false,
        'h',
    ),
    (
        "Titi Me Pregunto",
        "Bad Bunny",
        "Un Verano Sin Ti",
        "2022",
        243,
        true,
        'l',
    ),
    (
        "Moscow Mule",
        "Bad Bunny",
        "Un Verano Sin Ti",
        "2022",
        245,
        false,
        'l',
    ),
    (
        "Dakiti",
        "Bad Bunny",
        "EL ULTIMO TOUR",
        "2020",
        205,
        true,
        'l',
    ),
    (
        "Provenza",
        "Karol G",
        "Manana Sera Bonito",
        "2022",
        210,
        true,
        'l',
    ),
    (
        "TQG",
        "Karol G",
        "Manana Sera Bonito",
        "2023",
        199,
        false,
        'l',
    ),
    ("Despacito", "Luis Fonsi", "Vida", "2017", 229, true, 'l'),
    (
        "Vivir Mi Vida",
        "Marc Anthony",
        "3.0",
        "2013",
        253,
        false,
        'l',
    ),
    (
        "Bailando",
        "Enrique Iglesias",
        "Sex and Love",
        "2014",
        243,
        true,
        'l',
    ),
    ("Hawai", "Maluma", "PAPI JUANCHO", "2020", 201, false, 'l'),
    (
        "Ella Baila Sola",
        "Eslabon Armado",
        "DESVELADO",
        "2023",
        165,
        true,
        'l',
    ),
    ("Mi Gente", "J Balvin", "Vibras", "2017", 185, true, 'l'),
    ("Kill Bill", "SZA", "SOS", "2022", 153, true, 'b'),
    ("Snooze", "SZA", "SOS", "2022", 201, true, 'b'),
    ("Good Days", "SZA", "SOS", "2020", 279, false, 'b'),
    (
        "Earned It",
        "The Weeknd",
        "Beauty Behind the Madness",
        "2015",
        277,
        true,
        'b',
    ),
    (
        "The Hills",
        "The Weeknd",
        "Beauty Behind the Madness",
        "2015",
        242,
        true,
        'b',
    ),
    (
        "Die For You",
        "The Weeknd",
        "Starboy",
        "2016",
        260,
        false,
        'b',
    ),
    (
        "Crazy in Love",
        "Beyonce",
        "Dangerously in Love",
        "2003",
        236,
        true,
        'b',
    ),
    (
        "Halo",
        "Beyonce",
        "I Am Sasha Fierce",
        "2008",
        261,
        false,
        'b',
    ),
    (
        "Adorn",
        "Miguel",
        "Kaleidoscope Dream",
        "2012",
        228,
        false,
        'b',
    ),
    (
        "Best Part",
        "Daniel Caesar",
        "Freudian",
        "2017",
        209,
        true,
        'b',
    ),
    (
        "Location",
        "Khalid",
        "American Teen",
        "2017",
        219,
        false,
        'b',
    ),
    (
        "Get You",
        "Daniel Caesar",
        "Freudian",
        "2016",
        278,
        false,
        'b',
    ),
    (
        "Riptide",
        "Vance Joy",
        "Dream Your Life Away",
        "2013",
        204,
        true,
        'i',
    ),
    (
        "Electric Love",
        "BORNS",
        "Dopamine",
        "2015",
        218,
        false,
        'i',
    ),
    (
        "Take Me to Church",
        "Hozier",
        "Hozier",
        "2014",
        241,
        true,
        'i',
    ),
    ("Someone New", "Hozier", "Hozier", "2014", 226, false, 'i'),
    (
        "Ho Hey",
        "The Lumineers",
        "The Lumineers",
        "2012",
        163,
        true,
        'i',
    ),
    (
        "Ophelia",
        "The Lumineers",
        "Cleopatra",
        "2016",
        175,
        false,
        'i',
    ),
    (
        "Dog Days Are Over",
        "Florence + The Machine",
        "Lungs",
        "2009",
        252,
        true,
        'i',
    ),
    (
        "Fluorescent Adolescent",
        "Arctic Monkeys",
        "Favourite Worst Nightmare",
        "2007",
        183,
        false,
        'i',
    ),
    (
        "Motion Sickness",
        "Phoebe Bridgers",
        "Stranger in the Alps",
        "2017",
        229,
        false,
        'i',
    ),
    (
        "Scott Street",
        "Phoebe Bridgers",
        "Stranger in the Alps",
        "2017",
        296,
        true,
        'i',
    ),
    (
        "Take Five",
        "Dave Brubeck",
        "Time Out",
        "1959",
        324,
        false,
        'j',
    ),
    (
        "So What",
        "Miles Davis",
        "Kind of Blue",
        "1959",
        562,
        true,
        'j',
    ),
    (
        "Feeling Good",
        "Nina Simone",
        "I Put a Spell on You",
        "1965",
        174,
        true,
        'j',
    ),
    (
        "Fly Me to the Moon",
        "Frank Sinatra",
        "It Might as Well Be Swing",
        "1964",
        148,
        true,
        'j',
    ),
    (
        "The Girl from Ipanema",
        "Stan Getz",
        "Getz/Gilberto",
        "1964",
        318,
        false,
        'j',
    ),
    (
        "What a Wonderful World",
        "Louis Armstrong",
        "What a Wonderful World",
        "1967",
        139,
        true,
        'j',
    ),
    (
        "My Favorite Things",
        "John Coltrane",
        "My Favorite Things",
        "1961",
        818,
        false,
        'j',
    ),
    (
        "Blue in Green",
        "Miles Davis",
        "Kind of Blue",
        "1959",
        337,
        false,
        'j',
    ),
    (
        "Billie Jean",
        "Michael Jackson",
        "Thriller",
        "1982",
        294,
        true,
        'a',
    ),
    (
        "Beat It",
        "Michael Jackson",
        "Thriller",
        "1982",
        258,
        true,
        'a',
    ),
    (
        "Take On Me",
        "a-ha",
        "Hunting High and Low",
        "1985",
        225,
        true,
        'a',
    ),
    ("Africa", "Toto", "Toto IV", "1982", 295, true, 'a'),
    (
        "Dont Stop Believin",
        "Journey",
        "Escape",
        "1981",
        251,
        true,
        'a',
    ),
    (
        "Sweet Dreams",
        "Eurythmics",
        "Sweet Dreams",
        "1983",
        216,
        false,
        'a',
    ),
    (
        "Blue Monday",
        "New Order",
        "Power, Corruption & Lies",
        "1983",
        447,
        false,
        'a',
    ),
    (
        "Everybody Wants to Rule the World",
        "Tears for Fears",
        "Songs from the Big Chair",
        "1985",
        251,
        true,
        'a',
    ),
    (
        "Girls Just Want to Have Fun",
        "Cyndi Lauper",
        "Shes So Unusual",
        "1983",
        238,
        false,
        'a',
    ),
    (
        "Like a Prayer",
        "Madonna",
        "Like a Prayer",
        "1989",
        340,
        false,
        'a',
    ),
    (
        "Sunset Lover",
        "Petit Biscuit",
        "Presence",
        "2015",
        237,
        true,
        'f',
    ),
    (
        "Weightless",
        "Marconi Union",
        "Weightless",
        "2011",
        485,
        false,
        'f',
    ),
    (
        "Experience",
        "Ludovico Einaudi",
        "In a Time Lapse",
        "2013",
        315,
        true,
        'f',
    ),
    (
        "Nuvole Bianche",
        "Ludovico Einaudi",
        "Una Mattina",
        "2004",
        357,
        true,
        'f',
    ),
    ("Holocene", "Bon Iver", "Bon Iver", "2011", 337, false, 'f'),
    (
        "Skinny Love",
        "Bon Iver",
        "For Emma",
        "2008",
        239,
        true,
        'f',
    ),
    (
        "River Flows in You",
        "Yiruma",
        "First Love",
        "2001",
        188,
        true,
        'f',
    ),
    ("Intro", "The xx", "xx", "2009", 127, false, 'f'),
];
