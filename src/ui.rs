use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, BorderType, Cell, LineGauge, List, ListItem, Padding, Paragraph, Row, Table,
};

const SPOTIFY_GREEN: Color = Color::Rgb(29, 185, 84);
const BG_CANVAS: Color = Color::Rgb(0, 0, 0);
const BG_PANEL: Color = Color::Rgb(18, 18, 18);
const BG_ELEVATED: Color = Color::Rgb(32, 32, 32);
const BG_CHIP: Color = Color::Rgb(42, 42, 42);
const BG_BANNER: Color = Color::Rgb(22, 54, 35);
const TEXT_PRIMARY: Color = Color::Rgb(255, 255, 255);
const TEXT_SECONDARY: Color = Color::Rgb(179, 179, 179);
const TEXT_MUTED: Color = Color::Rgb(115, 115, 115);
const BORDER_SUBTLE: Color = Color::Rgb(42, 42, 42);

struct Playlist {
    icon: &'static str,
    name: &'static str,
    subtitle: &'static str,
    active: bool,
    accent: Color,
}

struct Track {
    number: &'static str,
    title: &'static str,
    artist: &'static str,
    album: &'static str,
    duration: &'static str,
    playing: bool,
    liked: bool,
}

const PLAYLISTS: &[Playlist] = &[
    Playlist {
        icon: "♥",
        name: "Canciones que te gustan",
        subtitle: "Playlist • 128 canciones",
        active: false,
        accent: Color::Rgb(118, 92, 232),
    },
    Playlist {
        icon: "♫",
        name: "Daily Mix 1",
        subtitle: "Playlist • Spotify",
        active: true,
        accent: SPOTIFY_GREEN,
    },
    Playlist {
        icon: "♫",
        name: "Coding Focus",
        subtitle: "Playlist • 42 canciones",
        active: false,
        accent: Color::Rgb(78, 168, 222),
    },
    Playlist {
        icon: "♫",
        name: "Discover Weekly",
        subtitle: "Playlist • Spotify",
        active: false,
        accent: Color::Rgb(224, 122, 95),
    },
    Playlist {
        icon: "♫",
        name: "Rock Classics",
        subtitle: "Playlist • 64 canciones",
        active: false,
        accent: Color::Rgb(231, 111, 81),
    },
    Playlist {
        icon: "♫",
        name: "Lo-Fi Beats",
        subtitle: "Playlist • 95 canciones",
        active: false,
        accent: Color::Rgb(244, 162, 97),
    },
    Playlist {
        icon: "♫",
        name: "Night Drive",
        subtitle: "Playlist • 31 canciones",
        active: false,
        accent: Color::Rgb(155, 93, 229),
    },
];

const TRACKS: &[Track] = &[
    Track {
        number: "1",
        title: "Blinding Lights",
        artist: "The Weeknd",
        album: "After Hours",
        duration: "3:20",
        playing: true,
        liked: true,
    },
    Track {
        number: "2",
        title: "As It Was",
        artist: "Harry Styles",
        album: "Harry's House",
        duration: "2:47",
        playing: false,
        liked: true,
    },
    Track {
        number: "3",
        title: "Levitating",
        artist: "Dua Lipa",
        album: "Future Nostalgia",
        duration: "3:23",
        playing: false,
        liked: false,
    },
    Track {
        number: "4",
        title: "Starboy",
        artist: "The Weeknd, Daft Punk",
        album: "Starboy",
        duration: "3:50",
        playing: false,
        liked: true,
    },
    Track {
        number: "5",
        title: "Heat Waves",
        artist: "Glass Animals",
        album: "Dreamland",
        duration: "3:58",
        playing: false,
        liked: false,
    },
    Track {
        number: "6",
        title: "Instant Crush",
        artist: "Daft Punk, Julian Casablancas",
        album: "Random Access Memories",
        duration: "5:37",
        playing: false,
        liked: true,
    },
    Track {
        number: "7",
        title: "Save Your Tears",
        artist: "The Weeknd",
        album: "After Hours",
        duration: "3:35",
        playing: false,
        liked: false,
    },
    Track {
        number: "8",
        title: "Midnight City",
        artist: "M83",
        album: "Hurry Up, We're Dreaming",
        duration: "4:03",
        playing: false,
        liked: true,
    },
];

pub fn draw(frame: &mut Frame) {
    let area = frame.area();
    frame.render_widget(Block::new().style(Style::new().bg(BG_CANVAS)), area);

    let [body, player] = area.layout(&Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(5),
    ]));

    let sidebar_width = if body.width >= 76 { 28 } else { 20 };

    if body.width >= 105 {
        let [sidebar, main, right] = body.layout(&Layout::horizontal([
            Constraint::Length(sidebar_width),
            Constraint::Fill(1),
            Constraint::Length(28),
        ]));
        draw_sidebar(frame, sidebar);
        draw_main(frame, main);
        draw_now_playing_panel(frame, right);
    } else {
        let [sidebar, main] = body.layout(&Layout::horizontal([
            Constraint::Length(sidebar_width),
            Constraint::Fill(1),
        ]));
        draw_sidebar(frame, sidebar);
        draw_main(frame, main);
    }

    draw_player_bar(frame, player);
}

fn panel_block<'a>(title: impl Into<Line<'a>>) -> Block<'a> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(BORDER_SUBTLE).bg(BG_PANEL))
        .style(Style::new().bg(BG_PANEL).fg(TEXT_PRIMARY))
        .title(title)
}

fn draw_sidebar(frame: &mut Frame, area: Rect) {
    let [nav_area, lib_area] = area.layout(&Layout::vertical([
        Constraint::Length(5),
        Constraint::Fill(1),
    ]));

    let nav_block = panel_block(Line::from(vec![
        Span::styled(" ● ", Style::new().fg(SPOTIFY_GREEN)),
        Span::styled("Spotuify ", Style::new().fg(TEXT_PRIMARY).bold()),
    ]))
    .padding(Padding::horizontal(1));

    let nav_lines = vec![
        Line::from(vec![
            Span::styled("⌂  ", Style::new().fg(SPOTIFY_GREEN).bold()),
            Span::styled("Inicio", Style::new().fg(TEXT_PRIMARY).bold()),
        ]),
        Line::from(vec![
            Span::styled("⌕  ", Style::new().fg(TEXT_SECONDARY)),
            Span::styled("Buscar", Style::new().fg(TEXT_SECONDARY)),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(nav_lines)
            .block(nav_block)
            .style(Style::new().bg(BG_PANEL)),
        nav_area,
    );

    let lib_block = panel_block(Line::from(Span::styled(
        " ▤ Tu biblioteca ",
        Style::new().fg(TEXT_SECONDARY).bold(),
    )))
    .padding(Padding::horizontal(1));
    let lib_inner = lib_block.inner(lib_area);
    frame.render_widget(lib_block, lib_area);

    let [chips_area, list_area] = lib_inner.layout(&Layout::vertical([
        Constraint::Length(2),
        Constraint::Fill(1),
    ]));

    let chips = Line::from(vec![
        Span::styled(
            " Playlists ",
            Style::new().bg(TEXT_PRIMARY).fg(BG_CANVAS).bold(),
        ),
        Span::raw(" "),
        Span::styled(
            " Artistas ",
            Style::new().bg(BG_CHIP).fg(TEXT_PRIMARY),
        ),
    ]);
    frame.render_widget(
        Paragraph::new(chips).style(Style::new().bg(BG_PANEL)),
        chips_area,
    );

    let items: Vec<ListItem> = PLAYLISTS
        .iter()
        .map(|p| {
            let row_bg = if p.active { BG_ELEVATED } else { BG_PANEL };
            let title_style = if p.active {
                Style::new().fg(SPOTIFY_GREEN).bold().bg(row_bg)
            } else {
                Style::new().fg(TEXT_PRIMARY).bg(row_bg)
            };
            let sub_style = Style::new().fg(TEXT_SECONDARY).bg(row_bg);

            ListItem::new(vec![
                Line::from(vec![
                    Span::styled(format!("{} ", p.icon), Style::new().fg(p.accent).bg(row_bg)),
                    Span::styled(p.name, title_style),
                ]),
                Line::from(Span::styled(format!("  {}", p.subtitle), sub_style)),
            ])
            .style(Style::new().bg(row_bg))
        })
        .collect();

    frame.render_widget(
        List::new(items).style(Style::new().bg(BG_PANEL)),
        list_area,
    );
}

fn draw_main(frame: &mut Frame, area: Rect) {
    let outer = panel_block(Line::default());
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let [top_bar, banner, tracks_area] = inner.layout(&Layout::vertical([
        Constraint::Length(3),
        Constraint::Length(7),
        Constraint::Fill(1),
    ]));

    draw_top_bar(frame, top_bar);
    draw_playlist_banner(frame, banner);
    draw_track_table(frame, tracks_area);
}

fn draw_top_bar(frame: &mut Frame, area: Rect) {
    let [nav_btns, search_box, profile] = area.layout(&Layout::horizontal([
        Constraint::Length(10),
        Constraint::Fill(1),
        Constraint::Length(14),
    ]));

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::raw(" "),
            Span::styled(" ◀ ", Style::new().bg(BG_ELEVATED).fg(TEXT_SECONDARY)),
            Span::raw(" "),
            Span::styled(" ▶ ", Style::new().bg(BG_ELEVATED).fg(TEXT_MUTED)),
        ]))
        .style(Style::new().bg(BG_PANEL)),
        nav_btns,
    );

    let search = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(BORDER_SUBTLE).bg(BG_ELEVATED))
        .style(Style::new().bg(BG_ELEVATED));
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" ⌕ ", Style::new().fg(TEXT_SECONDARY)),
            Span::styled("¿Qué quieres reproducir?", Style::new().fg(TEXT_MUTED)),
        ]))
        .block(search),
        search_box,
    );

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" ● ", Style::new().fg(SPOTIFY_GREEN)),
            Span::styled("Markus ", Style::new().fg(TEXT_PRIMARY).bold()),
        ]))
        .alignment(Alignment::Right)
        .style(Style::new().bg(BG_PANEL)),
        profile,
    );
}

fn draw_playlist_banner(frame: &mut Frame, area: Rect) {
    let banner_block = Block::new()
        .style(Style::new().bg(BG_BANNER))
        .padding(Padding::new(2, 2, 1, 0));
    let inner = banner_block.inner(area);
    frame.render_widget(banner_block, area);

    let [cover_area, meta_area] = inner.layout(&Layout::horizontal([
        Constraint::Length(12),
        Constraint::Fill(1),
    ]));

    let cover = vec![
        Line::from(Span::styled("██████████", Style::new().fg(SPOTIFY_GREEN).bg(BG_BANNER))),
        Line::from(Span::styled("██▓▓▓▓▓▓██", Style::new().fg(Color::Rgb(24, 150, 70)).bg(BG_BANNER))),
        Line::from(Span::styled("██▓ ♫  ▓██", Style::new().fg(TEXT_PRIMARY).bg(Color::Rgb(20, 120, 58)).bold())),
        Line::from(Span::styled("██▓▓▓▓▓▓██", Style::new().fg(Color::Rgb(24, 150, 70)).bg(BG_BANNER))),
        Line::from(Span::styled("██████████", Style::new().fg(SPOTIFY_GREEN).bg(BG_BANNER))),
    ];
    frame.render_widget(
        Paragraph::new(cover).style(Style::new().bg(BG_BANNER)),
        cover_area,
    );

    let meta = vec![
        Line::from(Span::styled(
            "PLAYLIST PÚBLICA",
            Style::new().fg(TEXT_PRIMARY).bold(),
        )),
        Line::from(Span::styled(
            "Daily Mix 1",
            Style::new()
                .fg(TEXT_PRIMARY)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            "The Weeknd, Harry Styles, Dua Lipa, Daft Punk y más",
            Style::new().fg(TEXT_SECONDARY),
        )),
        Line::from(vec![
            Span::styled("● Spotify", Style::new().fg(SPOTIFY_GREEN).bold()),
            Span::styled(" • 8 canciones, 30 min 33 s", Style::new().fg(TEXT_SECONDARY)),
        ]),
        Line::from(vec![
            Span::styled(
                "  ▶ Reproducir  ",
                Style::new().bg(SPOTIFY_GREEN).fg(BG_CANVAS).bold(),
            ),
            Span::raw("   "),
            Span::styled("♥", Style::new().fg(SPOTIFY_GREEN).bold()),
            Span::raw("   "),
            Span::styled("•••", Style::new().fg(TEXT_SECONDARY)),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(meta).style(Style::new().bg(BG_BANNER)),
        meta_area,
    );
}

fn draw_track_table(frame: &mut Frame, area: Rect) {
    let table_block = Block::new()
        .style(Style::new().bg(BG_PANEL))
        .padding(Padding::new(2, 2, 1, 0));

    let header = Row::new(vec![
        Cell::from("#"),
        Cell::from("Título"),
        Cell::from("Álbum"),
        Cell::from(""),
        Cell::from(Line::from("◷").alignment(Alignment::Right)),
    ])
    .style(
        Style::new()
            .fg(TEXT_MUTED)
            .add_modifier(Modifier::UNDERLINED),
    )
    .bottom_margin(1);

    let rows: Vec<Row> = TRACKS
        .iter()
        .map(|t| {
            let row_bg = if t.playing { BG_ELEVATED } else { BG_PANEL };
            let num_cell = if t.playing {
                Cell::from("▶").style(Style::new().fg(SPOTIFY_GREEN).bold())
            } else {
                Cell::from(t.number).style(Style::new().fg(TEXT_SECONDARY))
            };

            let title_style = if t.playing {
                Style::new().fg(SPOTIFY_GREEN).bold()
            } else {
                Style::new().fg(TEXT_PRIMARY)
            };

            let title_cell = Cell::from(Line::from(vec![
                Span::styled(t.title, title_style),
                Span::styled(format!("  {}", t.artist), Style::new().fg(TEXT_SECONDARY)),
            ]));

            let album_cell = Cell::from(t.album).style(Style::new().fg(TEXT_SECONDARY));
            let heart_cell = if t.liked {
                Cell::from("♥").style(Style::new().fg(SPOTIFY_GREEN))
            } else {
                Cell::from("♡").style(Style::new().fg(TEXT_MUTED))
            };
            let dur_cell = Cell::from(Line::from(t.duration).alignment(Alignment::Right))
                .style(Style::new().fg(TEXT_SECONDARY));

            Row::new(vec![num_cell, title_cell, album_cell, heart_cell, dur_cell])
                .style(Style::new().bg(row_bg))
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(3),
            Constraint::Fill(3),
            Constraint::Fill(2),
            Constraint::Length(2),
            Constraint::Length(6),
        ],
    )
    .header(header)
    .block(table_block)
    .column_spacing(2);

    frame.render_widget(table, area);
}

fn draw_now_playing_panel(frame: &mut Frame, area: Rect) {
    let block = panel_block(Line::from(Span::styled(
        " Daily Mix 1 ",
        Style::new().fg(TEXT_PRIMARY).bold(),
    )))
    .padding(Padding::new(1, 1, 1, 0));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [art_area, info_area, queue_area] = inner.layout(&Layout::vertical([
        Constraint::Length(9),
        Constraint::Length(4),
        Constraint::Fill(1),
    ]));

    let art = vec![
        Line::from(Span::styled("  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄  ", Style::new().fg(SPOTIFY_GREEN))),
        Line::from(Span::styled("  █▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓█  ", Style::new().fg(Color::Rgb(28, 130, 65)))),
        Line::from(Span::styled("  █▓▒▒▒▒▒▒▒▒▒▒▒▒▒▒▓█  ", Style::new().fg(Color::Rgb(24, 96, 52)))),
        Line::from(Span::styled("  █▓▒  AFTER HRS  ▒▓█  ", Style::new().fg(TEXT_PRIMARY).bold())),
        Line::from(Span::styled("  █▓▒    ♫  ▶    ▒▓█  ", Style::new().fg(SPOTIFY_GREEN).bold())),
        Line::from(Span::styled("  █▓▒▒▒▒▒▒▒▒▒▒▒▒▒▒▓█  ", Style::new().fg(Color::Rgb(24, 96, 52)))),
        Line::from(Span::styled("  █▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓█  ", Style::new().fg(Color::Rgb(28, 130, 65)))),
        Line::from(Span::styled("  ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀  ", Style::new().fg(SPOTIFY_GREEN))),
    ];
    frame.render_widget(
        Paragraph::new(art)
            .alignment(Alignment::Center)
            .style(Style::new().bg(BG_PANEL)),
        art_area,
    );

    let info = vec![
        Line::from(vec![
            Span::styled("Blinding Lights ", Style::new().fg(TEXT_PRIMARY).bold()),
            Span::styled("♥", Style::new().fg(SPOTIFY_GREEN)),
        ]),
        Line::from(Span::styled("The Weeknd", Style::new().fg(TEXT_SECONDARY))),
        Line::from(Span::styled("After Hours • 2020", Style::new().fg(TEXT_MUTED))),
    ];
    frame.render_widget(
        Paragraph::new(info).style(Style::new().bg(BG_PANEL)),
        info_area,
    );

    let queue_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(BORDER_SUBTLE).bg(BG_ELEVATED))
        .style(Style::new().bg(BG_ELEVATED))
        .title(Span::styled(
            " A continuación ",
            Style::new().fg(TEXT_PRIMARY).bold(),
        ))
        .padding(Padding::horizontal(1));

    let queue_lines = vec![
        Line::from(Span::styled("As It Was", Style::new().fg(TEXT_PRIMARY).bold())),
        Line::from(Span::styled("Harry Styles", Style::new().fg(TEXT_SECONDARY))),
        Line::from(""),
        Line::from(Span::styled("Levitating", Style::new().fg(TEXT_PRIMARY))),
        Line::from(Span::styled("Dua Lipa", Style::new().fg(TEXT_SECONDARY))),
        Line::from(""),
        Line::from(Span::styled("Starboy", Style::new().fg(TEXT_PRIMARY))),
        Line::from(Span::styled("The Weeknd", Style::new().fg(TEXT_SECONDARY))),
    ];
    frame.render_widget(
        Paragraph::new(queue_lines).block(queue_block),
        queue_area,
    );
}

fn draw_player_bar(frame: &mut Frame, area: Rect) {
    let bar_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(BORDER_SUBTLE).bg(BG_CANVAS))
        .style(Style::new().bg(BG_CANVAS))
        .padding(Padding::horizontal(1));
    let inner = bar_block.inner(area);
    frame.render_widget(bar_block, area);

    let [left, center, right] = inner.layout(&Layout::horizontal([
        Constraint::Percentage(30),
        Constraint::Percentage(40),
        Constraint::Percentage(30),
    ]));

    let now_playing = vec![
        Line::from(vec![
            Span::styled("♫ ", Style::new().fg(SPOTIFY_GREEN).bold()),
            Span::styled("Blinding Lights ", Style::new().fg(TEXT_PRIMARY).bold()),
            Span::styled("♥", Style::new().fg(SPOTIFY_GREEN)),
        ]),
        Line::from(Span::styled("  The Weeknd", Style::new().fg(TEXT_SECONDARY))),
    ];
    frame.render_widget(
        Paragraph::new(now_playing).style(Style::new().bg(BG_CANVAS)),
        left,
    );

    let [controls_area, progress_area] = center.layout(&Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(2),
    ]));

    let controls = Line::from(vec![
        Span::styled("⇄   ", Style::new().fg(SPOTIFY_GREEN)),
        Span::styled("⏮   ", Style::new().fg(TEXT_SECONDARY)),
        Span::styled(" ▶ ", Style::new().bg(TEXT_PRIMARY).fg(BG_CANVAS).bold()),
        Span::styled("   ⏭", Style::new().fg(TEXT_SECONDARY)),
        Span::styled("   ↻", Style::new().fg(TEXT_SECONDARY)),
    ]);
    frame.render_widget(
        Paragraph::new(controls)
            .alignment(Alignment::Center)
            .style(Style::new().bg(BG_CANVAS)),
        controls_area,
    );

    let gauge = LineGauge::default()
        .ratio(0.42)
        .filled_style(Style::new().fg(SPOTIFY_GREEN))
        .unfilled_style(Style::new().fg(Color::Rgb(70, 70, 70)))
        .label(Span::styled("01:24 / 03:20", Style::new().fg(TEXT_SECONDARY)))
        .style(Style::new().bg(BG_CANVAS));
    frame.render_widget(gauge, progress_area);

    let right_lines = vec![
        Line::from(vec![
            Span::styled("☰  ", Style::new().fg(TEXT_SECONDARY)),
            Span::styled("🔊 ", Style::new().fg(TEXT_PRIMARY)),
            Span::styled("━━━━━", Style::new().fg(SPOTIFY_GREEN)),
            Span::styled("━━", Style::new().fg(Color::Rgb(70, 70, 70))),
        ]),
        Line::from(Span::styled(
            "q / Esc salir",
            Style::new().fg(TEXT_MUTED),
        )),
    ];
    frame.render_widget(
        Paragraph::new(right_lines)
            .alignment(Alignment::Right)
            .style(Style::new().bg(BG_CANVAS)),
        right,
    );
}
