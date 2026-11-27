use image::{DynamicImage, Rgba, RgbaImage};
use ratatui::layout::Size;
use ratatui_image::picker::Picker;
use ratatui_image::protocol::Protocol;
use ratatui_image::{FilterType, Resize};

pub const TRANSPORT_COLS: u16 = 26;
pub const TRANSPORT_ROWS: u16 = 2;

pub const HEADER_ICON_COLS: u16 = 6;
pub const HEADER_ICON_ROWS: u16 = 3;
pub const HEADER_NAV_COLS: u16 = 10;
pub const HEADER_SEARCH_ICON_COLS: u16 = 2;
pub const HEADER_SEARCH_ICON_ROWS: u16 = 1;
pub const SIDEBAR_ICON_COLS: u16 = 4;
pub const SIDEBAR_ICON_ROWS: u16 = 2;

const CANVAS_W: u32 = 520;
const CANVAS_H: u32 = 80;
const BG_CANVAS: [u8; 3] = [0, 0, 0];
const BG_PANEL: [u8; 3] = [18, 18, 18];
const BG_DOCK: [u8; 3] = [13, 13, 13];
const BG_PILL: [u8; 3] = [28, 28, 28];
const BG_PILL_ACTIVE: [u8; 3] = [38, 38, 38];
const PILL_RING: [u8; 3] = [56, 56, 56];
const WHITE: [u8; 3] = [255, 255, 255];
const LIGHT_GRAY: [u8; 3] = [215, 215, 215];
const MUTED_GRAY: [u8; 3] = [125, 125, 125];
const SPOTIFY_GREEN: [u8; 3] = [29, 185, 84];

pub struct HeaderIcons {
    pub logo: Option<Protocol>,
    pub nav_arrows: Option<Protocol>,
    pub home_active: Option<Protocol>,
    pub home_inactive: Option<Protocol>,
    pub search_idle: Option<Protocol>,
    pub search_active: Option<Protocol>,
    pub profile: Option<Protocol>,
    pub library_idle: Option<Protocol>,
    pub library_focused: Option<Protocol>,
    pub liked_thumb: Option<Protocol>,
    pub playlist_thumb: Option<Protocol>,
}

pub fn render_header_icons(picker: &Picker) -> HeaderIcons {
    HeaderIcons {
        logo: render_logo_protocol(picker),
        nav_arrows: render_nav_arrows_protocol(picker),
        home_active: render_home_protocol(picker, true),
        home_inactive: render_home_protocol(picker, false),
        search_idle: render_search_protocol(picker, false),
        search_active: render_search_protocol(picker, true),
        profile: render_profile_protocol(picker),
        library_idle: render_library_icon_protocol(picker, false),
        library_focused: render_library_icon_protocol(picker, true),
        liked_thumb: render_liked_thumb_protocol(picker),
        playlist_thumb: render_playlist_thumb_protocol(picker),
    }
}

fn encode_icon(picker: &Picker, img: RgbaImage, cols: u16, rows: u16) -> Option<Protocol> {
    picker
        .new_protocol(
            DynamicImage::ImageRgba8(img),
            Size::new(cols, rows),
            Resize::Fit(Some(FilterType::Lanczos3)),
        )
        .ok()
}

fn render_logo_protocol(picker: &Picker) -> Option<Protocol> {
    let mut img = RgbaImage::from_pixel(
        120,
        120,
        Rgba([BG_CANVAS[0], BG_CANVAS[1], BG_CANVAS[2], 255]),
    );
    // Iconic vibrant green circle with three curved dark sound waves
    fill_circle(&mut img, 60.0, 60.0, 44.0, SPOTIFY_GREEN);
    // Three concentric arcs tilted slightly to the right (Spotify wave motif)
    let wave_cx = 55.0;
    let wave_cy = 104.0;
    stroke_arc(&mut img, wave_cx, wave_cy, 62.0, -1.96, -1.04, 4.4, BG_CANVAS);
    stroke_arc(&mut img, wave_cx, wave_cy, 47.0, -1.95, -1.07, 3.8, BG_CANVAS);
    stroke_arc(&mut img, wave_cx, wave_cy, 33.0, -1.92, -1.11, 3.2, BG_CANVAS);
    encode_icon(picker, img, HEADER_ICON_COLS, HEADER_ICON_ROWS)
}

fn render_nav_arrows_protocol(picker: &Picker) -> Option<Protocol> {
    let mut img = RgbaImage::from_pixel(
        200,
        120,
        Rgba([BG_CANVAS[0], BG_CANVAS[1], BG_CANVAS[2], 255]),
    );
    // Left circular back button
    fill_circle(&mut img, 50.0, 60.0, 36.0, BG_PILL);
    stroke_ring(&mut img, 50.0, 60.0, 36.0, 1.5, PILL_RING);
    stroke_segment(&mut img, (56.0, 44.0), (41.0, 60.0), 3.2, LIGHT_GRAY);
    stroke_segment(&mut img, (41.0, 60.0), (56.0, 76.0), 3.2, LIGHT_GRAY);

    // Right circular forward button (subtle/disabled state)
    fill_circle(&mut img, 150.0, 60.0, 36.0, [20, 20, 20]);
    stroke_ring(&mut img, 150.0, 60.0, 36.0, 1.5, [40, 40, 40]);
    stroke_segment(&mut img, (144.0, 44.0), (159.0, 60.0), 3.2, MUTED_GRAY);
    stroke_segment(&mut img, (159.0, 60.0), (144.0, 76.0), 3.2, MUTED_GRAY);

    encode_icon(picker, img, HEADER_NAV_COLS, HEADER_ICON_ROWS)
}

fn render_home_protocol(picker: &Picker, active: bool) -> Option<Protocol> {
    let mut img = RgbaImage::from_pixel(
        120,
        120,
        Rgba([BG_CANVAS[0], BG_CANVAS[1], BG_CANVAS[2], 255]),
    );
    let bg = if active { BG_PILL_ACTIVE } else { BG_PILL };
    let ring = if active { SPOTIFY_GREEN } else { PILL_RING };
    let fg = if active { WHITE } else { MUTED_GRAY };

    fill_circle(&mut img, 60.0, 60.0, 42.0, bg);
    stroke_ring(&mut img, 60.0, 60.0, 42.0, 2.0, ring);

    // Crisp house silhouette: roof + walls + centered door cutout
    fill_triangle(&mut img, (60.0, 34.0), (35.0, 56.0), (85.0, 56.0), fg);
    fill_rounded_rect(&mut img, 41.0, 53.0, 79.0, 81.0, 3.0, fg);
    fill_rounded_rect(&mut img, 54.0, 64.0, 66.0, 82.0, 2.0, bg);

    encode_icon(picker, img, HEADER_ICON_COLS, HEADER_ICON_ROWS)
}

fn render_search_protocol(picker: &Picker, focused: bool) -> Option<Protocol> {
    let bg = if focused { BG_PILL_ACTIVE } else { BG_PILL };
    let fg = if focused { SPOTIFY_GREEN } else { LIGHT_GRAY };
    let mut img = RgbaImage::from_pixel(48, 48, Rgba([bg[0], bg[1], bg[2], 255]));

    // Magnifying glass lens + diagonal handle
    stroke_ring(&mut img, 20.0, 20.0, 11.5, 2.4, fg);
    stroke_segment(&mut img, (29.0, 29.0), (39.5, 39.5), 2.8, fg);

    encode_icon(picker, img, HEADER_SEARCH_ICON_COLS, HEADER_SEARCH_ICON_ROWS)
}

fn render_profile_protocol(picker: &Picker) -> Option<Protocol> {
    let mut img = RgbaImage::from_pixel(
        120,
        120,
        Rgba([BG_CANVAS[0], BG_CANVAS[1], BG_CANVAS[2], 255]),
    );
    let inner_bg = [24, 46, 34];
    fill_circle(&mut img, 60.0, 60.0, 42.0, inner_bg);
    stroke_ring(&mut img, 60.0, 60.0, 42.0, 2.5, SPOTIFY_GREEN);

    // User silhouette (head + shoulders clipped inside the avatar circle)
    fill_circle(&mut img, 60.0, 47.0, 12.5, WHITE);
    fill_circle_clipped(&mut img, 60.0, 91.0, 27.0, (60.0, 60.0, 39.0), WHITE);

    // Bright green online indicator dot at bottom-right with dark cutout ring
    fill_circle(&mut img, 90.0, 89.0, 12.5, BG_CANVAS);
    fill_circle(&mut img, 90.0, 89.0, 8.5, SPOTIFY_GREEN);

    encode_icon(picker, img, HEADER_ICON_COLS, HEADER_ICON_ROWS)
}

fn render_library_icon_protocol(picker: &Picker, focused: bool) -> Option<Protocol> {
    let mut img = RgbaImage::from_pixel(
        80,
        80,
        Rgba([BG_PANEL[0], BG_PANEL[1], BG_PANEL[2], 255]),
    );
    let fg = if focused { SPOTIFY_GREEN } else { LIGHT_GRAY };
    // Iconic Spotify "Your Library" 3-books silhouette: two vertical spines + one tilted spine
    fill_rounded_rect(&mut img, 14.0, 14.0, 23.0, 66.0, 3.0, fg);
    fill_rounded_rect(&mut img, 30.0, 14.0, 39.0, 66.0, 3.0, fg);
    stroke_segment(&mut img, (48.0, 18.0), (63.0, 62.0), 4.5, fg);
    encode_icon(picker, img, SIDEBAR_ICON_COLS, SIDEBAR_ICON_ROWS)
}

fn render_liked_thumb_protocol(picker: &Picker) -> Option<Protocol> {
    let mut img = RgbaImage::from_pixel(
        80,
        80,
        Rgba([BG_PANEL[0], BG_PANEL[1], BG_PANEL[2], 255]),
    );
    // Smooth diagonal Spotify Liked Songs gradient (deep violet -> periwinkle -> soft mint)
    fill_rounded_gradient_rect(
        &mut img,
        4.0,
        4.0,
        76.0,
        76.0,
        12.0,
        [72, 22, 235],
        [156, 206, 214],
    );
    // Crisp anti-aliased white heart in center
    fill_circle(&mut img, 32.0, 35.0, 10.5, WHITE);
    fill_circle(&mut img, 48.0, 35.0, 10.5, WHITE);
    fill_triangle(&mut img, (22.5, 39.0), (57.5, 39.0), (40.0, 58.5), WHITE);
    encode_icon(picker, img, SIDEBAR_ICON_COLS, SIDEBAR_ICON_ROWS)
}

fn render_playlist_thumb_protocol(picker: &Picker) -> Option<Protocol> {
    let mut img = RgbaImage::from_pixel(
        80,
        80,
        Rgba([BG_PANEL[0], BG_PANEL[1], BG_PANEL[2], 255]),
    );
    fill_rounded_gradient_rect(
        &mut img,
        4.0,
        4.0,
        76.0,
        76.0,
        12.0,
        [52, 52, 58],
        [30, 30, 34],
    );
    // Crisp beamed musical note (♫)
    let fg = [185, 185, 192];
    stroke_segment(&mut img, (33.0, 53.0), (33.0, 26.0), 2.8, fg);
    stroke_segment(&mut img, (54.0, 49.0), (54.0, 22.0), 2.8, fg);
    stroke_segment(&mut img, (33.0, 26.0), (54.0, 22.0), 3.6, fg);
    fill_circle(&mut img, 28.0, 54.0, 6.5, fg);
    fill_circle(&mut img, 49.0, 50.0, 6.5, fg);
    encode_icon(picker, img, SIDEBAR_ICON_COLS, SIDEBAR_ICON_ROWS)
}

fn fill_rounded_gradient_rect(
    img: &mut RgbaImage,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    r: f32,
    top_left: [u8; 3],
    bot_right: [u8; 3],
) {
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    let hx = (x1 - x0) * 0.5 - r;
    let hy = (y1 - y0) * 0.5 - r;
    let w = (x1 - x0).max(1.0);
    let h = (y1 - y0).max(1.0);
    let min_x = (x0 - 1.5).floor() as i32;
    let max_x = (x1 + 1.5).ceil() as i32;
    let min_y = (y0 - 1.5).floor() as i32;
    let max_y = (y1 + 1.5).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let px = (fx - cx).abs() - hx;
            let py = (fy - cy).abs() - hy;
            let out_d = (px.max(0.0).powi(2) + py.max(0.0).powi(2)).sqrt();
            let in_d = px.max(py).min(0.0);
            let sdf = out_d + in_d - r;
            let alpha = (0.5 - sdf).clamp(0.0, 1.0);
            if alpha > 0.0 {
                let t = (((fx - x0) / w + (fy - y0) / h) * 0.5).clamp(0.0, 1.0);
                let rgb = [
                    (top_left[0] as f32 * (1.0 - t) + bot_right[0] as f32 * t).round() as u8,
                    (top_left[1] as f32 * (1.0 - t) + bot_right[1] as f32 * t).round() as u8,
                    (top_left[2] as f32 * (1.0 - t) + bot_right[2] as f32 * t).round() as u8,
                ];
                blend_pixel(img, x, y, rgb, alpha);
            }
        }
    }
}

pub fn render_transport_protocol(
    picker: &Picker,
    is_playing: bool,
    shuffle: bool,
    repeat: bool,
) -> Option<Protocol> {
    let mut img = RgbaImage::from_pixel(
        CANVAS_W,
        CANVAS_H,
        Rgba([BG_DOCK[0], BG_DOCK[1], BG_DOCK[2], 255]),
    );

    // 1. Shuffle (left)
    let shf_color = if shuffle { SPOTIFY_GREEN } else { MUTED_GRAY };
    stroke_segment(&mut img, (48.0, 27.0), (60.0, 27.0), 3.0, shf_color);
    stroke_segment(&mut img, (60.0, 27.0), (74.0, 49.0), 3.0, shf_color);
    stroke_segment(&mut img, (74.0, 49.0), (85.0, 49.0), 3.0, shf_color);
    fill_triangle(&mut img, (82.0, 42.0), (82.0, 56.0), (92.0, 49.0), shf_color);

    stroke_segment(&mut img, (48.0, 49.0), (60.0, 49.0), 3.0, shf_color);
    stroke_segment(&mut img, (60.0, 49.0), (74.0, 27.0), 3.0, shf_color);
    stroke_segment(&mut img, (74.0, 27.0), (85.0, 27.0), 3.0, shf_color);
    fill_triangle(&mut img, (82.0, 20.0), (82.0, 34.0), (92.0, 27.0), shf_color);
    if shuffle {
        fill_circle(&mut img, 68.0, 68.0, 3.6, SPOTIFY_GREEN);
    }

    // 2. Previous track (|◀)
    fill_rounded_rect(&mut img, 146.0, 21.0, 153.0, 55.0, 2.5, LIGHT_GRAY);
    fill_triangle(
        &mut img,
        (155.0, 38.0),
        (181.0, 21.0),
        (181.0, 55.0),
        LIGHT_GRAY,
    );

    // 3. Play / Pause circular Spotify button (center)
    fill_circle(&mut img, 260.0, 40.0, 34.0, WHITE);
    if is_playing {
        fill_rounded_rect(&mut img, 247.0, 23.0, 256.0, 57.0, 2.5, BG_DOCK);
        fill_rounded_rect(&mut img, 264.0, 23.0, 273.0, 57.0, 2.5, BG_DOCK);
    } else {
        fill_triangle(
            &mut img,
            (251.0, 21.0),
            (251.0, 59.0),
            (280.0, 40.0),
            BG_DOCK,
        );
    }

    // 4. Next track (▶|)
    fill_triangle(
        &mut img,
        (339.0, 21.0),
        (339.0, 55.0),
        (365.0, 38.0),
        LIGHT_GRAY,
    );
    fill_rounded_rect(&mut img, 367.0, 21.0, 374.0, 55.0, 2.5, LIGHT_GRAY);

    // 5. Repeat (right)
    let rep_color = if repeat { SPOTIFY_GREEN } else { MUTED_GRAY };
    // Top half going right + arrowhead
    stroke_segment(&mut img, (434.0, 38.0), (434.0, 28.0), 3.0, rep_color);
    stroke_segment(&mut img, (434.0, 28.0), (439.0, 24.0), 3.0, rep_color);
    stroke_segment(&mut img, (439.0, 24.0), (464.0, 24.0), 3.0, rep_color);
    fill_triangle(&mut img, (461.0, 17.0), (461.0, 31.0), (471.0, 24.0), rep_color);

    // Bottom half going left + arrowhead
    stroke_segment(&mut img, (469.0, 38.0), (469.0, 48.0), 3.0, rep_color);
    stroke_segment(&mut img, (469.0, 48.0), (464.0, 52.0), 3.0, rep_color);
    stroke_segment(&mut img, (464.0, 52.0), (439.0, 52.0), 3.0, rep_color);
    fill_triangle(&mut img, (442.0, 45.0), (442.0, 59.0), (432.0, 52.0), rep_color);
    if repeat {
        fill_circle(&mut img, 452.0, 68.0, 3.6, SPOTIFY_GREEN);
    }

    let dyn_img = DynamicImage::ImageRgba8(img);
    picker
        .new_protocol(
            dyn_img,
            Size::new(TRANSPORT_COLS, TRANSPORT_ROWS),
            Resize::Fit(Some(FilterType::Lanczos3)),
        )
        .ok()
}

fn blend_pixel(img: &mut RgbaImage, x: i32, y: i32, rgb: [u8; 3], alpha: f32) {
    if alpha <= 0.0 || x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 {
        return;
    }
    let a = alpha.clamp(0.0, 1.0);
    let p = img.get_pixel_mut(x as u32, y as u32);
    for c in 0..3 {
        let dst = p[c] as f32;
        let src = rgb[c] as f32;
        p[c] = (src * a + dst * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
    }
    p[3] = 255;
}

fn fill_circle_clipped(
    img: &mut RgbaImage,
    cx: f32,
    cy: f32,
    r: f32,
    clip: (f32, f32, f32),
    rgb: [u8; 3],
) {
    let min_x = (cx - r - 1.5).floor() as i32;
    let max_x = (cx + r + 1.5).ceil() as i32;
    let min_y = (cy - r - 1.5).floor() as i32;
    let max_y = (cy + r + 1.5).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let d1 = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
            let d2 = ((px - clip.0).powi(2) + (py - clip.1).powi(2)).sqrt();
            let a1 = (r + 0.5 - d1).clamp(0.0, 1.0);
            let a2 = (clip.2 + 0.5 - d2).clamp(0.0, 1.0);
            blend_pixel(img, x, y, rgb, a1.min(a2));
        }
    }
}

fn stroke_ring(
    img: &mut RgbaImage,
    cx: f32,
    cy: f32,
    r: f32,
    half_width: f32,
    rgb: [u8; 3],
) {
    let outer = r + half_width;
    let min_x = (cx - outer - 1.5).floor() as i32;
    let max_x = (cx + outer + 1.5).ceil() as i32;
    let min_y = (cy - outer - 1.5).floor() as i32;
    let max_y = (cy + outer + 1.5).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let dist = ((dx * dx + dy * dy).sqrt() - r).abs();
            let alpha = (half_width + 0.5 - dist).clamp(0.0, 1.0);
            blend_pixel(img, x, y, rgb, alpha);
        }
    }
}

fn stroke_arc(
    img: &mut RgbaImage,
    cx: f32,
    cy: f32,
    r: f32,
    start_angle: f32,
    end_angle: f32,
    half_width: f32,
    rgb: [u8; 3],
) {
    let outer = r + half_width;
    let min_x = (cx - outer - 1.5).floor() as i32;
    let max_x = (cx + outer + 1.5).ceil() as i32;
    let min_y = (cy - outer - 1.5).floor() as i32;
    let max_y = (cy + outer + 1.5).ceil() as i32;
    let p0 = (cx + r * start_angle.cos(), cy + r * start_angle.sin());
    let p1 = (cx + r * end_angle.cos(), cy + r * end_angle.sin());
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let dx = px - cx;
            let dy = py - cy;
            let ang = dy.atan2(dx);
            let dist = if ang >= start_angle && ang <= end_angle {
                ((dx * dx + dy * dy).sqrt() - r).abs()
            } else {
                let d0 = ((px - p0.0).powi(2) + (py - p0.1).powi(2)).sqrt();
                let d1 = ((px - p1.0).powi(2) + (py - p1.1).powi(2)).sqrt();
                d0.min(d1)
            };
            let alpha = (half_width + 0.5 - dist).clamp(0.0, 1.0);
            blend_pixel(img, x, y, rgb, alpha);
        }
    }
}

fn fill_circle(img: &mut RgbaImage, cx: f32, cy: f32, r: f32, rgb: [u8; 3]) {
    let min_x = (cx - r - 1.5).floor() as i32;
    let max_x = (cx + r + 1.5).ceil() as i32;
    let min_y = (cy - r - 1.5).floor() as i32;
    let max_y = (cy + r + 1.5).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let alpha = (r + 0.5 - dist).clamp(0.0, 1.0);
            blend_pixel(img, x, y, rgb, alpha);
        }
    }
}

fn fill_rounded_rect(
    img: &mut RgbaImage,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    r: f32,
    rgb: [u8; 3],
) {
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    let hx = (x1 - x0) * 0.5 - r;
    let hy = (y1 - y0) * 0.5 - r;
    let min_x = (x0 - 1.5).floor() as i32;
    let max_x = (x1 + 1.5).ceil() as i32;
    let min_y = (y0 - 1.5).floor() as i32;
    let max_y = (y1 + 1.5).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = (x as f32 + 0.5 - cx).abs() - hx;
            let py = (y as f32 + 0.5 - cy).abs() - hy;
            let out_d = (px.max(0.0).powi(2) + py.max(0.0).powi(2)).sqrt();
            let in_d = px.max(py).min(0.0);
            let sdf = out_d + in_d - r;
            let alpha = (0.5 - sdf).clamp(0.0, 1.0);
            blend_pixel(img, x, y, rgb, alpha);
        }
    }
}

fn dist_to_segment(px: f32, py: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let abx = b.0 - a.0;
    let aby = b.1 - a.1;
    let len2 = abx * abx + aby * aby;
    if len2 <= 1e-6 {
        return ((px - a.0).powi(2) + (py - a.1).powi(2)).sqrt();
    }
    let t = (((px - a.0) * abx + (py - a.1) * aby) / len2).clamp(0.0, 1.0);
    let qx = a.0 + t * abx;
    let qy = a.1 + t * aby;
    ((px - qx).powi(2) + (py - qy).powi(2)).sqrt()
}

fn stroke_segment(
    img: &mut RgbaImage,
    a: (f32, f32),
    b: (f32, f32),
    radius: f32,
    rgb: [u8; 3],
) {
    let min_x = (a.0.min(b.0) - radius - 1.5).floor() as i32;
    let max_x = (a.0.max(b.0) + radius + 1.5).ceil() as i32;
    let min_y = (a.1.min(b.1) - radius - 1.5).floor() as i32;
    let max_y = (a.1.max(b.1) + radius + 1.5).ceil() as i32;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let d = dist_to_segment(x as f32 + 0.5, y as f32 + 0.5, a, b);
            let alpha = (radius + 0.5 - d).clamp(0.0, 1.0);
            blend_pixel(img, x, y, rgb, alpha);
        }
    }
}

fn fill_triangle(
    img: &mut RgbaImage,
    a: (f32, f32),
    b: (f32, f32),
    c: (f32, f32),
    rgb: [u8; 3],
) {
    let min_x = (a.0.min(b.0).min(c.0) - 1.5).floor() as i32;
    let max_x = (a.0.max(b.0).max(c.0) + 1.5).ceil() as i32;
    let min_y = (a.1.min(b.1).min(c.1) - 1.5).floor() as i32;
    let max_y = (a.1.max(b.1).max(c.1) + 1.5).ceil() as i32;

    let cross = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| -> f32 {
        (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
    };
    let winding = cross(a, b, c).signum();

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let p = (x as f32 + 0.5, y as f32 + 0.5);
            let s0 = cross(a, b, p) * winding;
            let s1 = cross(b, c, p) * winding;
            let s2 = cross(c, a, p) * winding;
            let inside = s0 >= 0.0 && s1 >= 0.0 && s2 >= 0.0;
            let d = dist_to_segment(p.0, p.1, a, b)
                .min(dist_to_segment(p.0, p.1, b, c))
                .min(dist_to_segment(p.0, p.1, c, a));
            let sdf = if inside { -d } else { d };
            let alpha = (0.5 - sdf).clamp(0.0, 1.0);
            blend_pixel(img, x, y, rgb, alpha);
        }
    }
}
