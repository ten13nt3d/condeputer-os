//! Cheap cyberpunk render tricks that stay legible on a 320x170 panel:
//! ordered dither, scanlines and a short glitch tear. Each takes a rect and
//! draws only inside it, so callers can keep the effect off text.

use crate::canvas::Canvas;
use crate::color::{Color, mix};
use crate::geom::Rect;
use crate::theme::Theme;

/// 4x4 Bayer thresholds, 0-255. Low values are darker.
const BAYER4: [[u8; 4]; 4] = [
    [0, 128, 32, 160],
    [192, 64, 224, 96],
    [48, 176, 16, 144],
    [240, 112, 208, 80],
];

/// The threshold at `(x, y)`. `density` above it means "draw here".
pub fn bayer4(x: i32, y: i32) -> u8 {
    BAYER4[(y & 3) as usize][(x & 3) as usize]
}

/// Dot `r` with `col` where the ordered pattern passes `density` (0-255).
/// `density` 32 is a quiet texture; 128 is a checkerboard.
pub fn dither_fill(c: &mut Canvas, r: Rect, col: Color, density: u8) {
    let r = r.intersect(&c.bounds());
    for y in r.y..r.bottom() {
        for x in r.x..r.right() {
            if bayer4(x, y) < density {
                c.set(x, y, col);
            }
        }
    }
}

/// Darken every `step` rows inside `r`, so a flat fill reads as a CRT.
pub fn scanlines(c: &mut Canvas, r: Rect, step: i32, col: Color, alpha: u8) {
    if step < 1 {
        return;
    }
    let r = r.intersect(&c.bounds());
    let mut y = r.y;
    while y < r.bottom() {
        c.fill_alpha(Rect::new(r.x, y, r.w, 1), col, alpha);
        y += step;
    }
}

/// Tear `w` pixels of row `y` sideways by `dx`, then split pink above and
/// blue below the tear. Out-of-bounds pixels are dropped by `Canvas::set`.
pub fn glitch(c: &mut Canvas, x: i32, y: i32, w: i32, dx: i32, hot: Color, cold: Color) {
    if w <= 0 || y < 0 || y >= c.height() {
        return;
    }
    let row: Vec<Color> = (x..x + w).map(|px| c.get(px, y)).collect();
    for (i, px) in row.into_iter().enumerate() {
        c.set(x + i as i32 + dx, y, px);
    }
    c.hline(x, x + w, y - 1, hot);
    c.hline(x, x + w, y + 1, cold);
}

/// The whole-screen treatment: texture only the background, so text and bars
/// keep their contrast, then an occasional tear. Call it after a screen draws
/// and before the frame is flushed.
pub fn cyberpunk(c: &mut Canvas, t: &Theme, phase: u8) {
    let r = c.bounds();
    let bg = t.c.bg;
    let dot = mix(bg, t.c.surface, 90);
    for y in r.y..r.bottom() {
        for x in r.x..r.right() {
            if c.get(x, y) == bg && bayer4(x, y) < 28 {
                c.set(x, y, dot);
            }
        }
    }
    let mut y = r.y;
    while y < r.bottom() {
        for x in r.x..r.right() {
            if c.get(x, y) == bg {
                c.blend_px(x, y, t.c.surface, 70);
            }
        }
        y += 4;
    }
    if phase % 5 == 0 {
        let gy = 8 + (phase as i32 * 37) % (c.height() - 16);
        glitch(c, 12, gy, 60, 1, t.c.tints[3], t.c.info);
    }
    if phase % 7 == 3 {
        let gy = 8 + (phase as i32 * 53) % (c.height() - 16);
        glitch(c, 100, gy, 120, -1, t.c.tints[3], t.c.info);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::hex;
    use crate::theme::Theme;

    #[test]
    fn cyberpunk_textures_the_background_and_leaves_ink_alone() {
        let t = Theme::default();
        let mut c = Canvas::new(32, 32);
        c.fill(c.bounds(), t.c.bg);
        c.fill(Rect::new(0, 0, 8, 8), t.c.fg);
        cyberpunk(&mut c, &t, 1);
        assert_eq!(c.get(0, 0), t.c.fg);
        assert!(c.pixels().iter().any(|&p| p != t.c.bg && p != t.c.fg));
    }

    #[test]
    fn dither_alternates_and_stays_inside() {
        let mut c = Canvas::new(8, 8);
        let bg = hex("#000000");
        let fg = hex("#ffffff");
        c.fill(c.bounds(), bg);
        dither_fill(&mut c, Rect::new(0, 0, 4, 4), fg, 128);
        assert_eq!(c.get(0, 0), fg);
        assert_eq!(c.get(1, 0), bg);
        assert_eq!(c.get(4, 0), bg);
    }

    #[test]
    fn glitch_shifts_a_row_and_splits_colours() {
        let mut c = Canvas::new(8, 8);
        let bg = hex("#000000");
        let fg = hex("#ffffff");
        let hot = hex("#ff00ff");
        let cold = hex("#00ffff");
        c.fill(c.bounds(), bg);
        c.fill(Rect::new(1, 4, 2, 1), fg);
        glitch(&mut c, 1, 4, 4, 1, hot, cold);
        assert_eq!(c.get(3, 4), fg);
        assert_eq!(c.get(4, 4), bg);
        assert_eq!(c.get(1, 3), hot);
        assert_eq!(c.get(1, 5), cold);
    }
}
