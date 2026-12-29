//! The loadout: the Cardputer as a choom. A level and XP bar up top, three
//! skill trees (apps, software, firmware) in the middle, and the hardware
//! chrome in the slots below. The shell owns the data; this only draws it.

use crate::canvas::Canvas;
use crate::color::{Color, mix};
use crate::fx;
use crate::geom::Rect;
use crate::icon::{self, IconSize};
use crate::theme::Theme;
use crate::widgets;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

impl Rarity {
    fn rank(self) -> u8 {
        match self {
            Rarity::Common => 1,
            Rarity::Uncommon => 2,
            Rarity::Rare => 3,
            Rarity::Epic => 4,
            Rarity::Legendary => 5,
        }
    }

    fn colour(self, t: &Theme) -> Color {
        match self {
            Rarity::Common => t.c.muted,
            Rarity::Uncommon => t.c.accent,
            Rarity::Rare => t.c.info,
            Rarity::Epic => t.c.tints[3],
            Rarity::Legendary => t.c.warning,
        }
    }
}

pub struct Node<'a> {
    pub icon: &'a str,
    pub name: &'a str,
    /// 0 is locked, 1-3 are the pips.
    pub level: u8,
}

pub struct Slot<'a> {
    pub icon: &'a str,
    pub name: &'a str,
    pub rarity: Rarity,
}

pub struct Loadout<'a> {
    pub level: u8,
    pub xp: u32,
    pub xp_next: u32,
    pub apps: &'a [Node<'a>],
    pub software: &'a [Node<'a>],
    pub firmware: &'a [Node<'a>],
    pub equipment: &'a [Slot<'a>],
    /// Frame counter for the glitch.
    pub phase: u8,
}

const COL_X: [i32; 3] = [14, 116, 218];
const COL_W: i32 = 92;
const NODE_H: i32 = 15;
const NODE_PITCH: i32 = 18;
const TREE_Y: i32 = 56;

pub fn draw(c: &mut Canvas, t: &Theme, l: &Loadout) {
    let r = c.bounds();
    c.clear(r, t.c.bg);
    fx::dither_fill(c, r, mix(t.c.bg, t.c.surface, 90), 28);
    fx::scanlines(c, r, 4, t.c.surface, 70);
    brackets(c, t);

    // Header: name, level badge, XP.
    widgets::text_in(c, t.f.title, Rect::new(16, 8, 120, 20), "CHOOM", t.c.accent);
    widgets::text_in(
        c,
        t.f.small,
        Rect::new(90, 12, 120, 12),
        "// LOADOUT",
        t.c.muted,
    );
    let badge = Rect::new(246, 8, 58, 14);
    c.stroke_round_rect(badge, 2, t.c.border);
    let mut lv = [0u8; 6];
    let lvl = level_text(&mut lv, l.level);
    widgets::text_centre(c, t.f.small_bold, badge, lvl, t.c.accent);

    let xp = Rect::new(16, 28, 288, 10);
    let mut xb = [0u8; 16];
    let xps = xp_text(&mut xb, l.xp, l.xp_next);
    widgets::text_in(c, t.f.small, xp, xps, t.c.muted);
    xp_bar(c, t, Rect::new(16, 38, 288, 5), l.xp, l.xp_next);

    // Three trees, same layout each.
    tree(c, t, COL_X[0], "APPS", l.apps);
    tree(c, t, COL_X[1], "SOFT", l.software);
    tree(c, t, COL_X[2], "FIRMWARE", l.firmware);

    // Chrome slots along the bottom.
    widgets::text_in(
        c,
        t.f.small_bold,
        Rect::new(14, 127, 80, 9),
        "CHROME",
        t.c.muted,
    );
    for (i, s) in l.equipment.iter().take(4).enumerate() {
        slot(c, t, 10 + i as i32 * 76, 137, 72, 24, s);
    }

    if l.phase % 6 == 0 {
        fx::glitch(c, 180, 38, 90, 1, t.c.tints[3], t.c.info);
    }
    if l.phase % 7 == 2 {
        fx::glitch(c, 60, 128, 140, -1, t.c.tints[3], t.c.info);
    }
}

fn tree(c: &mut Canvas, t: &Theme, x: i32, title: &str, nodes: &[Node]) {
    widgets::text_in(
        c,
        t.f.small_bold,
        Rect::new(x, 46, COL_W, 9),
        title,
        t.c.muted,
    );
    let last = TREE_Y + (nodes.len().min(4) as i32 - 1) * NODE_PITCH + NODE_H;
    c.vline(x + 7, TREE_Y, last, mix(t.c.bg, t.c.border, 70));
    for (i, n) in nodes.iter().take(4).enumerate() {
        node(c, t, x, TREE_Y + i as i32 * NODE_PITCH, n);
    }
}

fn node(c: &mut Canvas, t: &Theme, x: i32, y: i32, n: &Node) {
    let r = Rect::new(x, y, COL_W, NODE_H);
    c.round_rect(r, 2, mix(t.c.bg, t.c.surface, 150));
    let live = n.level > 0;
    let ink = if live { t.c.accent } else { t.c.muted };
    icon::draw(c, n.icon, IconSize::Tiny, x + 3, y + 2, ink);
    let name = Rect::new(x + 18, y, COL_W - 38, NODE_H);
    widgets::text_in(
        c,
        t.f.small_bold,
        name,
        n.name,
        if live { t.c.fg } else { t.c.muted },
    );
    pips(
        c,
        x + COL_W - 17,
        y + 6,
        n.level.min(3),
        3,
        ink,
        mix(t.c.bg, t.c.muted, 60),
    );
    if n.level >= 3 {
        c.stroke_round_rect(r, 2, t.c.accent);
    }
}

fn slot(c: &mut Canvas, t: &Theme, x: i32, y: i32, w: i32, h: i32, s: &Slot) {
    let r = Rect::new(x, y, w, h);
    let col = s.rarity.colour(t);
    c.round_rect(r, 2, mix(t.c.bg, t.c.surface, 150));
    c.stroke_round_rect(r, 2, col);
    icon::draw(c, s.icon, IconSize::Tiny, x + 4, y + 3, col);
    let name = Rect::new(x + 20, y + 2, w - 22, 12);
    widgets::text_in(c, t.f.small, name, s.name, t.c.fg);
    pips(
        c,
        x + 4,
        y + h - 8,
        s.rarity.rank(),
        5,
        col,
        mix(t.c.bg, col, 50),
    );
}

fn pips(c: &mut Canvas, x: i32, y: i32, on: u8, total: u8, lit: Color, off: Color) {
    for i in 0..total {
        let col = if i < on { lit } else { off };
        c.fill(Rect::new(x + i as i32 * 5, y, 3, 3), col);
    }
}

fn xp_bar(c: &mut Canvas, t: &Theme, r: Rect, xp: u32, next: u32) {
    c.stroke_round_rect(r, 1, t.c.border);
    let pct = xp
        .min(next)
        .checked_mul(100)
        .and_then(|v| v.checked_div(next))
        .unwrap_or(0) as u8;
    let inner = r.w - 4;
    let fill = ((inner * pct as i32) + 50) / 100;
    if fill > 0 {
        let lit = Rect::new(r.x + 2, r.y + 2, fill.max(1), r.h - 4);
        c.fill(lit, t.c.accent);
        fx::dither_fill(c, lit, mix(t.c.accent, t.c.bg, 90), 40);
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

fn level_text(buf: &mut [u8; 6], n: u8) -> &str {
    buf[0] = b'L';
    buf[1] = b'V';
    buf[2] = b'L';
    buf[3] = b' ';
    buf[4] = b'0' + (n / 10) % 10;
    buf[5] = b'0' + n % 10;
    std::str::from_utf8(&buf[..6]).unwrap_or("")
}

fn xp_text(buf: &mut [u8; 16], xp: u32, next: u32) -> &str {
    let mut n = 0;
    for b in b"XP " {
        buf[n] = *b;
        n += 1;
    }
    n = put(buf, n, xp);
    buf[n] = b'/';
    n += 1;
    n = put(buf, n, next);
    std::str::from_utf8(&buf[..n]).unwrap_or("")
}

fn put(buf: &mut [u8; 16], mut n: usize, mut v: u32) -> usize {
    let mut digits = [0u8; 10];
    let mut d = 0;
    if v == 0 {
        buf[n] = b'0';
        return n + 1;
    }
    while v > 0 {
        digits[d] = b'0' + (v % 10) as u8;
        v /= 10;
        d += 1;
    }
    while d > 0 {
        d -= 1;
        buf[n] = digits[d];
        n += 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    const APPS: &[Node] = &[
        Node {
            icon: "wifi",
            name: "WIFI",
            level: 3,
        },
        Node {
            icon: "radio-tower",
            name: "SDR",
            level: 1,
        },
        Node {
            icon: "globe",
            name: "LORA",
            level: 2,
        },
        Node {
            icon: "smartphone",
            name: "VOIP",
            level: 0,
        },
    ];
    const SOFTWARE: &[Node] = &[
        Node {
            icon: "layout-grid",
            name: "MULTI",
            level: 2,
        },
        Node {
            icon: "palette",
            name: "THEME",
            level: 1,
        },
        Node {
            icon: "shopping-bag",
            name: "STORE",
            level: 3,
        },
        Node {
            icon: "square-terminal",
            name: "SSH",
            level: 2,
        },
    ];
    const FIRMWARE: &[Node] = &[
        Node {
            icon: "cpu",
            name: "CPU",
            level: 2,
        },
        Node {
            icon: "globe",
            name: "GPS",
            level: 1,
        },
        Node {
            icon: "radio-tower",
            name: "IR",
            level: 1,
        },
        Node {
            icon: "volume-2",
            name: "AUDIO",
            level: 3,
        },
    ];
    const CHROME: &[Slot] = &[
        Slot {
            icon: "radio-tower",
            name: "CC1101",
            rarity: Rarity::Rare,
        },
        Slot {
            icon: "globe",
            name: "GPS",
            rarity: Rarity::Uncommon,
        },
        Slot {
            icon: "wifi",
            name: "NRF24",
            rarity: Rarity::Epic,
        },
        Slot {
            icon: "mic",
            name: "MIC",
            rarity: Rarity::Common,
        },
    ];

    fn sample<'a>() -> Loadout<'a> {
        Loadout {
            level: 7,
            xp: 420,
            xp_next: 500,
            apps: APPS,
            software: SOFTWARE,
            firmware: FIRMWARE,
            equipment: CHROME,
            phase: 1,
        }
    }

    #[test]
    fn draws_level_xp_trees_and_chrome() {
        let t = Theme::default();
        let mut c = Canvas::new(t.m.width, t.m.height);
        draw(&mut c, &t, &sample());
        assert!(c.pixels().contains(&t.c.border));
        assert!(c.pixels().contains(&t.c.accent));
        assert!(c.pixels().contains(&t.c.info));
        assert!(c.pixels().contains(&t.c.tints[3]));
        let ink = c.pixels().iter().filter(|&&p| p != t.c.bg).count();
        assert!(ink > 1500, "only {ink} lit pixels");
    }

    #[test]
    fn level_and_xp_text_fit() {
        let mut lv = [0u8; 6];
        assert_eq!(level_text(&mut lv, 7), "LVL 07");
        let mut xb = [0u8; 16];
        assert_eq!(xp_text(&mut xb, 420, 500), "XP 420/500");
    }
}
