//! The status glance: a full-screen card with the clock, tailnet, Wi-Fi
//! SSID and signal, battery, CPU and disk. Corner brackets in FUI blue,
//! a quiet dither and the odd glitch tear. Every value is passed in; the
//! shell owns the timers and the hardware reads.

use crate::canvas::Canvas;
use crate::color::{Color, mix};
use crate::fx;
use crate::geom::Rect;
use crate::theme::Theme;
use crate::widgets::{self, Battery};

pub struct Glance<'a> {
    pub clock: &'a str,
    pub date: &'a str,
    pub ssid: &'a str,
    /// 0-4 bars.
    pub signal: u8,
    pub battery: Option<Battery>,
    pub tailnet: Option<&'a str>,
    pub tailnet_up: bool,
    pub uptime: &'a str,
    pub cpu: Option<u8>,
    pub disk: Option<u8>,
    /// Frame counter. Drives the glitch so it is deterministic and cheap.
    pub phase: u8,
}

const PAD: i32 = 14;
const ROW: i32 = 22;
const BAR_H: i32 = 8;

pub fn draw(c: &mut Canvas, t: &Theme, g: &Glance) {
    let r = c.bounds();
    c.clear(r, t.c.bg);

    // Texture first, so text stays on top.
    fx::dither_fill(c, r, mix(t.c.bg, t.c.surface, 90), 28);
    fx::scanlines(c, r, 4, t.c.surface, 70);

    brackets(c, t);

    // Clock and date.
    let clock = Rect::new(20, 10, 150, 30);
    widgets::text_in(c, t.f.big, clock, g.clock, t.c.fg);
    let date = Rect::new(20, 40, 150, 12);
    widgets::text_in(c, t.f.small, date, g.date, t.c.muted);

    // Tailnet, top right.
    if let Some(ip) = g.tailnet {
        let col = if g.tailnet_up {
            t.c.accent
        } else {
            t.c.critical
        };
        let label = Rect::new(170, 10, 136, 12);
        widgets::text_right(c, t.f.small, 306, label, "TAILNET", t.c.muted);
        let value = Rect::new(170, 24, 136, 12);
        let left = widgets::text_right(c, t.f.small_bold, 306, value, ip, col);
        c.circle((left - 6) as f32, (value.y + value.h / 2) as f32, 2.5, col);
    }

    let mut y = 58;
    row_wifi(c, t, g, y);
    y += ROW;
    row_battery(c, t, g, y);
    y += ROW;
    row_bar(c, t, "CPU", g.cpu, t.c.info, y);
    y += ROW;
    row_bar(c, t, "DISK", g.disk, t.c.tints[2], y);
    y += ROW;
    row_uptime(c, t, g, y);

    // A tear across the clock, occasionally, and a second low streak.
    if g.phase % 5 == 0 {
        fx::glitch(c, PAD, 18, 70, 1, t.c.tints[3], t.c.info);
    }
    if g.phase % 7 == 3 {
        fx::glitch(c, 120, 120, 150, -1, t.c.tints[3], t.c.info);
    }
}

fn brackets(c: &mut Canvas, t: &Theme) {
    let arm = 14;
    let th = 2;
    let col = t.c.border;
    let (w, h) = (c.width(), c.height());
    let (x0, y0, x1, y1) = (5, 5, w - 6, h - 6);
    c.fill(Rect::new(x0, y0, arm, th), col);
    c.fill(Rect::new(x0, y0, th, arm), col);
    c.fill(Rect::new(x1 - arm + 1, y0, arm, th), col);
    c.fill(Rect::new(x1 - th + 1, y0, th, arm), col);
    c.fill(Rect::new(x0, y1 - th + 1, arm, th), col);
    c.fill(Rect::new(x0, y1 - arm + 1, th, arm), col);
    c.fill(Rect::new(x1 - arm + 1, y1 - th + 1, arm, th), col);
    c.fill(Rect::new(x1 - th + 1, y1 - arm + 1, th, arm), col);
}

fn label(c: &mut Canvas, t: &Theme, y: i32, word: &str) {
    widgets::text_in(
        c,
        t.f.small_bold,
        Rect::new(PAD, y, 48, BAR_H + 4),
        word,
        t.c.muted,
    );
}

fn row_wifi(c: &mut Canvas, t: &Theme, g: &Glance, y: i32) {
    label(c, t, y, "WIFI");
    let ssid = Rect::new(PAD + 48, y, 190, BAR_H + 4);
    widgets::text_in(c, t.f.small_bold, ssid, g.ssid, t.c.fg);
    wifi_bars(c, t, 264, y + 1, g.signal.min(4));
}

/// Four rising bars, 3 px wide so they read on the panel's RGB565 pixels.
fn wifi_bars(c: &mut Canvas, t: &Theme, x: i32, y: i32, level: u8) {
    let h = 12;
    let on = if level == 0 { t.c.muted } else { t.c.accent };
    let off = mix(t.c.bg, t.c.muted, 80);
    for i in 0..4 {
        let bh = 3 + i * (h - 3) / 3;
        let col = if (i as u8) < level { on } else { off };
        c.fill(Rect::new(x + i * 4, y + h - bh, 3, bh), col);
    }
}

fn row_battery(c: &mut Canvas, t: &Theme, g: &Glance, y: i32) {
    label(c, t, y, "BATT");
    let Some(b) = g.battery else {
        widgets::text_in(
            c,
            t.f.small,
            Rect::new(PAD + 48, y, 120, BAR_H + 4),
            "no battery",
            t.c.muted,
        );
        return;
    };
    let col = if b.charging {
        t.c.accent
    } else if b.percent <= 5 {
        t.c.critical
    } else if b.percent <= 20 {
        t.c.warning
    } else {
        t.c.accent
    };
    bar(c, t, PAD + 48, y, 180, b.percent, col);
    let mut buf = [0u8; 4];
    let pct = percent(&mut buf, b.percent);
    widgets::text_right(
        c,
        t.f.small_bold,
        306,
        Rect::new(0, y, 306, BAR_H + 4),
        pct,
        col,
    );
}

fn row_bar(c: &mut Canvas, t: &Theme, word: &str, value: Option<u8>, col: Color, y: i32) {
    label(c, t, y, word);
    let Some(v) = value else {
        widgets::text_in(
            c,
            t.f.small,
            Rect::new(PAD + 48, y, 120, BAR_H + 4),
            "--",
            t.c.muted,
        );
        return;
    };
    bar(c, t, PAD + 48, y, 180, v, col);
    let mut buf = [0u8; 4];
    let pct = percent(&mut buf, v);
    widgets::text_right(
        c,
        t.f.small_bold,
        306,
        Rect::new(0, y, 306, BAR_H + 4),
        pct,
        col,
    );
}

fn row_uptime(c: &mut Canvas, t: &Theme, g: &Glance, y: i32) {
    label(c, t, y, "UP");
    widgets::text_in(
        c,
        t.f.small_bold,
        Rect::new(PAD + 48, y, 120, BAR_H + 4),
        g.uptime,
        t.c.fg,
    );
}

fn bar(c: &mut Canvas, t: &Theme, x: i32, y: i32, w: i32, pct: u8, col: Color) {
    let frame = Rect::new(x, y, w, BAR_H);
    c.stroke_round_rect(frame, 1, t.c.border);
    let inner = w - 4;
    let fill = ((inner * pct.min(100) as i32) + 50) / 100;
    if fill > 0 {
        let r = Rect::new(x + 2, y + 2, fill.max(1), BAR_H - 4);
        c.fill(r, col);
        // A little texture on the lit part, so the bar reads as a tube.
        fx::dither_fill(c, r, mix(col, t.c.bg, 90), 40);
    }
}

fn percent(buf: &mut [u8; 4], p: u8) -> &str {
    let p = p.min(100);
    let mut len = 0;
    if p >= 100 {
        buf[len] = b'1';
        len += 1;
    }
    if p >= 10 {
        buf[len] = b'0' + (p / 10 % 10);
        len += 1;
    }
    buf[len] = b'0' + p % 10;
    buf[len + 1] = b'%';
    std::str::from_utf8(&buf[..len + 2]).unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample<'a>() -> Glance<'a> {
        Glance {
            clock: "23:43",
            date: "tue 28 nov",
            ssid: "condezero",
            signal: 3,
            battery: Some(Battery {
                percent: 82,
                charging: false,
            }),
            tailnet: Some("100.64.235.87"),
            tailnet_up: true,
            uptime: "2d 04h",
            cpu: Some(37),
            disk: Some(64),
            phase: 1,
        }
    }

    #[test]
    fn brackets_are_fui_blue_and_the_card_has_ink() {
        let t = Theme::default();
        let mut c = Canvas::new(t.m.width, t.m.height);
        draw(&mut c, &t, &sample());
        assert_eq!(c.get(5, 5), t.c.border);
        assert_eq!(c.get(314, 5), t.c.border);
        assert_eq!(c.get(5, 164), t.c.border);
        assert_eq!(c.get(314, 164), t.c.border);
        let ink = c.pixels().iter().filter(|&&p| p != t.c.bg).count();
        assert!(ink > 500, "only {ink} lit pixels");
    }

    #[test]
    fn low_battery_uses_the_critical_colour() {
        let t = Theme::default();
        let mut c = Canvas::new(t.m.width, t.m.height);
        let mut g = sample();
        g.battery = Some(Battery {
            percent: 4,
            charging: false,
        });
        draw(&mut c, &t, &g);
        assert!(c.pixels().contains(&t.c.critical));
    }
}
