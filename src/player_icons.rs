use image::{DynamicImage, Rgba, RgbaImage};
use ratatui::layout::Size;
use ratatui_image::picker::Picker;
use ratatui_image::protocol::Protocol;
use ratatui_image::{FilterType, Resize};

pub const TRANSPORT_COLS: u16 = 26;
pub const TRANSPORT_ROWS: u16 = 2;

const CANVAS_W: u32 = 520;
const CANVAS_H: u32 = 80;
const BG_DOCK: [u8; 3] = [13, 13, 13];
const WHITE: [u8; 3] = [255, 255, 255];
const LIGHT_GRAY: [u8; 3] = [215, 215, 215];
const MUTED_GRAY: [u8; 3] = [125, 125, 125];
const SPOTIFY_GREEN: [u8; 3] = [29, 185, 84];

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
    if alpha <= 0.0 || x < 0 || y < 0 || x >= CANVAS_W as i32 || y >= CANVAS_H as i32 {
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
