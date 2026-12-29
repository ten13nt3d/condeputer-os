//! Full-screen tweens between two Canvas states. The caller owns the
//! `from` and `to` canvases and asks for a composed frame at `now_ms`.
//! A 50 Hz panel refresh gives 20 ms a frame, so a 200 ms slide costs
//! 10 flushes of the whole panel. Partial-flush paths in the shell
//! come back once `done()` returns true.
//!
//! Three kinds cover what the shell needs: slide left or right between
//! home pages, zoom with a small spring overshoot when an app opens,
//! fade when a dialog closes.

use crate::canvas::Canvas;
use crate::color;
use crate::geom::Rect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    SlideLeft,
    SlideRight,
    SlideUp,
    SlideDown,
    /// Zoom around a focal pixel in the `to` canvas, so an app opens
    /// from the tile the user pressed instead of the middle.
    Zoom {
        fx: i32,
        fy: i32,
    },
    Fade,
}

impl Kind {
    /// What JARVIS-UI-SPEC budgets each kind: slide 200 ms, zoom 150 ms,
    /// fade 120 ms. Keep these the same across every call site so the
    /// device feels consistent.
    pub const fn default_dur_ms(self) -> u32 {
        match self {
            Kind::SlideLeft | Kind::SlideRight | Kind::SlideUp | Kind::SlideDown => 200,
            Kind::Zoom { .. } => 150,
            Kind::Fade => 120,
        }
    }
}

/// A live tween. Keep it on the shell between frames; drop it once
/// `done()`.
pub struct Transition {
    pub kind: Kind,
    pub start_ms: u64,
    pub dur_ms: u32,
}

impl Transition {
    pub fn new(kind: Kind, now_ms: u64) -> Self {
        Transition {
            kind,
            start_ms: now_ms,
            dur_ms: kind.default_dur_ms(),
        }
    }

    pub fn with_dur(kind: Kind, dur_ms: u32, now_ms: u64) -> Self {
        Transition {
            kind,
            start_ms: now_ms,
            dur_ms,
        }
    }

    /// Linear progress 0..=1 at `now_ms`. 1 past the end, so
    /// `done()` and `render()` both settle.
    pub fn linear(&self, now_ms: u64) -> f32 {
        if self.dur_ms == 0 {
            return 1.0;
        }
        let elapsed = now_ms.saturating_sub(self.start_ms) as f32;
        (elapsed / self.dur_ms as f32).clamp(0.0, 1.0)
    }

    pub fn done(&self, now_ms: u64) -> bool {
        self.linear(now_ms) >= 1.0
    }

    /// Draws the intermediate frame into `out`. Both canvases must be
    /// the same size as `out`; a mismatch silently clips to the
    /// intersection.
    pub fn render(&self, out: &mut Canvas, from: &Canvas, to: &Canvas, now_ms: u64) {
        let t = self.linear(now_ms);
        match self.kind {
            Kind::SlideLeft => slide(out, from, to, -1, 0, ease_cubic_out(t)),
            Kind::SlideRight => slide(out, from, to, 1, 0, ease_cubic_out(t)),
            Kind::SlideUp => slide(out, from, to, 0, -1, ease_cubic_out(t)),
            Kind::SlideDown => slide(out, from, to, 0, 1, ease_cubic_out(t)),
            Kind::Zoom { fx, fy } => zoom(out, from, to, fx, fy, spring(t)),
            Kind::Fade => fade(out, from, to, ease_linear(t)),
        }
    }
}

/// `1 - (1 - t)^3`. Starts fast, settles smoothly.
pub fn ease_cubic_out(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

/// `1 - e^(-12t) cos(10t)`. One overshoot around t=0.23 that peaks
/// near 4 percent, then settles at 1. The spec's `e^(-6t)` ran to
/// 18 percent on the device, which read as a jitter not a bounce.
/// Past t=1 clamps to 1 so the final frame equals the `to` canvas.
pub fn spring(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t >= 1.0 {
        return 1.0;
    }
    1.0 - (-12.0 * t).exp() * (10.0 * t).cos()
}

/// Identity under [0, 1].
pub fn ease_linear(t: f32) -> f32 {
    t.clamp(0.0, 1.0)
}

/// Shifts both canvases by the eased progress. One slides out, the
/// other slides in from the opposite edge.
fn slide(out: &mut Canvas, from: &Canvas, to: &Canvas, dx: i32, dy: i32, p: f32) {
    let w = out.width();
    let h = out.height();
    let ox = (dx as f32 * p * w as f32) as i32;
    let oy = (dy as f32 * p * h as f32) as i32;
    out.fill(out.bounds(), 0);
    draw_shifted(out, from, -ox, -oy);
    draw_shifted(out, to, -ox + dx * w, -oy + dy * h);
}

/// Copies every pixel of `src` into `out`, offset by `(tx, ty)`. Pixels
/// outside `out` are dropped.
fn draw_shifted(out: &mut Canvas, src: &Canvas, tx: i32, ty: i32) {
    let bounds = out.bounds();
    let placed = Rect::new(tx, ty, src.width(), src.height());
    let r = bounds.intersect(&placed);
    if r.is_empty() {
        return;
    }
    for y in r.y..r.bottom() {
        let sy = y - ty;
        for x in r.x..r.right() {
            let sx = x - tx;
            out.set(x, y, src.get(sx, sy));
        }
    }
}

/// Scales `to` by `s` around `(fx, fy)` and composes over a darkened
/// `from`. At s=1 the `to` canvas is full size; at s<1 it appears
/// smaller, letting the dimmed `from` show around it.
fn zoom(out: &mut Canvas, from: &Canvas, to: &Canvas, fx: i32, fy: i32, s: f32) {
    let w = out.width();
    let h = out.height();
    draw_shifted(out, from, 0, 0);
    let dim = (s.min(1.0) * 220.0) as u8;
    if dim > 0 {
        out.fill_alpha(Rect::new(0, 0, w, h), 0, dim);
    }
    let scale = s.max(0.001);
    for y in 0..h {
        for x in 0..w {
            let sx = fx + ((x - fx) as f32 / scale) as i32;
            let sy = fy + ((y - fy) as f32 / scale) as i32;
            if sx >= 0 && sx < to.width() && sy >= 0 && sy < to.height() {
                out.set(x, y, to.get(sx, sy));
            }
        }
    }
}

/// Alpha blend `to` over `from`, pixel by pixel.
fn fade(out: &mut Canvas, from: &Canvas, to: &Canvas, p: f32) {
    let w = out.width();
    let h = out.height();
    let a = (p.clamp(0.0, 1.0) * 255.0) as u8;
    for y in 0..h {
        for x in 0..w {
            let f = from.get(x, y);
            let t = to.get(x, y);
            out.set(x, y, color::blend(f, t, a));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::{Color, rgb};

    fn solid(w: i32, h: i32, c: Color) -> Canvas {
        let mut canvas = Canvas::new(w, h);
        canvas.fill(canvas.bounds(), c);
        canvas
    }

    #[test]
    fn ease_cubic_out_starts_at_zero_ends_at_one_and_slows_near_the_end() {
        assert_eq!(ease_cubic_out(0.0), 0.0);
        assert_eq!(ease_cubic_out(1.0), 1.0);
        let mid = ease_cubic_out(0.5);
        assert!(mid > 0.8, "{mid} should be past halfway by t=0.5");
    }

    #[test]
    fn spring_overshoots_once_and_settles_at_one() {
        assert_eq!(spring(0.0), 0.0);
        assert_eq!(spring(1.0), 1.0);
        let peak = (1..=99)
            .map(|i| spring(i as f32 / 100.0))
            .fold(f32::MIN, f32::max);
        assert!(peak > 1.0, "spring should overshoot, peak {peak}");
        assert!(peak < 1.08, "overshoot capped near 5 percent, peak {peak}");
    }

    #[test]
    fn linear_progress_follows_elapsed_time_and_clamps_past_the_end() {
        let tr = Transition::with_dur(Kind::Fade, 200, 1_000);
        assert_eq!(tr.linear(1_000), 0.0);
        assert!((tr.linear(1_100) - 0.5).abs() < 1e-5);
        assert_eq!(tr.linear(1_200), 1.0);
        assert_eq!(tr.linear(5_000), 1.0, "past the end stays at 1");
        assert!(tr.done(1_300));
    }

    #[test]
    fn a_zero_duration_tween_is_done_at_start() {
        let tr = Transition::with_dur(Kind::Fade, 0, 100);
        assert_eq!(tr.linear(100), 1.0);
        assert!(tr.done(100));
    }

    #[test]
    fn slide_at_t_zero_is_from_at_t_one_is_to() {
        let from = solid(8, 4, rgb(255, 0, 0));
        let to = solid(8, 4, rgb(0, 255, 0));
        let mut out = Canvas::new(8, 4);
        let start = Transition::new(Kind::SlideLeft, 0);
        start.render(&mut out, &from, &to, 0);
        assert_eq!(out.get(0, 0), from.get(0, 0));
        assert_eq!(out.get(7, 3), from.get(7, 3));
        start.render(&mut out, &from, &to, start.dur_ms as u64);
        assert_eq!(out.get(0, 0), to.get(0, 0));
        assert_eq!(out.get(7, 3), to.get(7, 3));
    }

    #[test]
    fn slide_at_the_midpoint_shows_both_canvases() {
        let from = solid(10, 2, rgb(255, 0, 0));
        let to = solid(10, 2, rgb(0, 0, 255));
        let mut out = Canvas::new(10, 2);
        let tr = Transition::with_dur(Kind::SlideLeft, 100, 0);
        tr.render(&mut out, &from, &to, 50);
        // Ease-cubic-out at 0.5 passes 0.5, so the split sits past centre.
        let any_from = (0..10).any(|x| out.get(x, 0) == from.get(0, 0));
        let any_to = (0..10).any(|x| out.get(x, 0) == to.get(0, 0));
        assert!(any_from && any_to, "midpoint should show both sides");
    }

    #[test]
    fn fade_midway_blends_the_two_colours() {
        let from = solid(2, 2, rgb(0, 0, 0));
        let to = solid(2, 2, rgb(255, 255, 255));
        let mut out = Canvas::new(2, 2);
        let tr = Transition::with_dur(Kind::Fade, 100, 0);
        tr.render(&mut out, &from, &to, 50);
        let p = out.get(0, 0);
        assert_ne!(p, from.get(0, 0), "fade midway is not black");
        assert_ne!(p, to.get(0, 0), "fade midway is not white");
    }

    #[test]
    fn zoom_at_t_one_fills_with_the_to_canvas() {
        let from = solid(8, 8, rgb(255, 0, 0));
        let to = solid(8, 8, rgb(0, 255, 0));
        let mut out = Canvas::new(8, 8);
        let tr = Transition::with_dur(Kind::Zoom { fx: 4, fy: 4 }, 100, 0);
        tr.render(&mut out, &from, &to, 100);
        for y in 0..8 {
            for x in 0..8 {
                assert_eq!(out.get(x, y), to.get(x, y));
            }
        }
    }
}
