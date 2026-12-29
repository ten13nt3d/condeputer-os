//! Renders the choom loadout at panel size and 3x into mockups/. Run from
//! the workspace root:
//!
//!     cargo run -p gh0st-ui --example loadout
//!
//! The data is static: this is the visual contract before the shell reads
//! apps, settings and hardware.

use gh0st_ui::Canvas;
use gh0st_ui::loadout::{self, Loadout, Node, Rarity, Slot};
use gh0st_ui::snapshot::write_png;
use gh0st_ui::theme::Theme;
use std::path::PathBuf;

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

fn main() {
    let t = Theme::default();
    let out = PathBuf::from("mockups");
    std::fs::create_dir_all(&out).unwrap();

    for (name, phase) in [("loadout", 1), ("loadout-glitch", 0)] {
        let mut c = Canvas::new(t.m.width, t.m.height);
        let l = Loadout {
            level: 7,
            xp: 420,
            xp_next: 500,
            apps: APPS,
            software: SOFTWARE,
            firmware: FIRMWARE,
            equipment: CHROME,
            phase,
        };
        loadout::draw(&mut c, &t, &l);
        let path = out.join(format!("{name}@3x.png"));
        write_png(&c, &path, 3).unwrap();
        println!("{}", path.display());
    }
}
