//! Renders the status glance at panel size and 3x into mockups/. Run from
//! the workspace root:
//!
//!     cargo run -p gh0st-ui --example glance
//!
//! One frame is calm, the other has the glitch tear, so both states can be
//! checked before the shell wires the widget in.

use gh0st_ui::Canvas;
use gh0st_ui::glance::{self, Glance};
use gh0st_ui::snapshot::write_png;
use gh0st_ui::theme::Theme;
use gh0st_ui::widgets::Battery;
use std::path::PathBuf;

fn main() {
    let t = Theme::default();
    let out = PathBuf::from("mockups");
    std::fs::create_dir_all(&out).unwrap();

    for (name, phase) in [("glance", 1), ("glance-glitch", 0)] {
        let mut c = Canvas::new(t.m.width, t.m.height);
        let g = Glance {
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
            phase,
        };
        glance::draw(&mut c, &t, &g);
        let path = out.join(format!("{name}@3x.png"));
        write_png(&c, &path, 3).unwrap();
        println!("{}", path.display());
    }
}
