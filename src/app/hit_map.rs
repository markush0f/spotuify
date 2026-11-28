//! Per-frame clickable/scrollable terminal rectangles populated during `ui::draw`.
//!
//! Recording regions during rendering guarantees hit-testing always matches the
//! active responsive layout without duplicating layout math.

use ratatui::layout::Rect;

use super::SearchTab;

#[derive(Default, Debug, Clone)]
pub struct UiHitMap {
    pub nav_back: Option<Rect>,
    pub nav_fwd: Option<Rect>,
    pub home_btn: Option<Rect>,
    pub search_box: Option<Rect>,
    pub search_hint: Option<Rect>,

    pub sidebar_area: Option<Rect>,
    pub library_toggle: Option<Rect>,
    pub playlist_cards: Vec<(Rect, usize)>,

    pub banner_play_btn: Option<Rect>,
    pub banner_heart_btn: Option<Rect>,

    pub search_tabs: Vec<(Rect, SearchTab)>,
    pub detail_tabs: Vec<(Rect, bool)>,
    pub detail_back_btn: Option<Rect>,

    pub tracks_area: Option<Rect>,
    pub track_rows: Vec<(Rect, usize)>,
    pub track_play_cells: Vec<(Rect, usize)>,
    pub track_heart_cells: Vec<(Rect, usize)>,
    pub result_rows: Vec<(Rect, usize)>,

    pub queue_items: Vec<(Rect, usize)>,
    pub now_playing_heart: Option<Rect>,

    pub scrubber_bar: Option<Rect>,
    pub transport_shuffle: Option<Rect>,
    pub transport_prev: Option<Rect>,
    pub transport_play: Option<Rect>,
    pub transport_next: Option<Rect>,
    pub transport_repeat: Option<Rect>,
    pub player_heart: Option<Rect>,
    pub volume_area: Option<Rect>,
    pub volume_slider: Option<Rect>,
    pub volume_mute: Option<Rect>,
}

impl UiHitMap {
    /// Clears all hit regions while preserving Vec capacities (zero per-frame allocations).
    pub fn clear(&mut self) {
        self.nav_back = None;
        self.nav_fwd = None;
        self.home_btn = None;
        self.search_box = None;
        self.search_hint = None;

        self.sidebar_area = None;
        self.library_toggle = None;
        self.playlist_cards.clear();

        self.banner_play_btn = None;
        self.banner_heart_btn = None;

        self.search_tabs.clear();
        self.detail_tabs.clear();
        self.detail_back_btn = None;

        self.tracks_area = None;
        self.track_rows.clear();
        self.track_play_cells.clear();
        self.track_heart_cells.clear();
        self.result_rows.clear();

        self.queue_items.clear();
        self.now_playing_heart = None;

        self.scrubber_bar = None;
        self.transport_shuffle = None;
        self.transport_prev = None;
        self.transport_play = None;
        self.transport_next = None;
        self.transport_repeat = None;
        self.player_heart = None;
        self.volume_area = None;
        self.volume_slider = None;
        self.volume_mute = None;
    }
}

pub(super) fn rect_contains(rect: Rect, col: u16, row: u16) -> bool {
    rect.width > 0
        && rect.height > 0
        && col >= rect.x
        && col < rect.x.saturating_add(rect.width)
        && row >= rect.y
        && row < rect.y.saturating_add(rect.height)
}
