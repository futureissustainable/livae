//! Livae's icons: Lucide (https://lucide.dev, ISC licence, see `THIRD_PARTY_LUCIDE_LICENSE.md`), the pack T3 Code
//! uses, so the Mac, the PC and T3 show the same marks (Mateus, 04.11.2026). Only the icons Livae shows are vendored,
//! unchanged, in `assets/lucide`: a 24 grid, stroke 2, round caps and joins.

use crate::paint::{self, Image};

macro_rules! icons {
    ($($icon:ident => $file:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Icon {
            $($icon),*
        }

        impl Icon {
            pub const ALL: &'static [Icon] = &[$(Icon::$icon),*];

            /// Lucide's name for it ("notebook-pen").
            pub fn name(self) -> &'static str {
                match self {
                    $(Icon::$icon => $file),*
                }
            }

            fn svg(self) -> &'static str {
                match self {
                    $(Icon::$icon => include_str!(concat!("../../../assets/lucide/", $file, ".svg"))),*
                }
            }
        }
    };
}

icons! {
    Activity => "activity",
    AppWindow => "app-window",
    Atom => "atom",
    Book => "book",
    Calculator => "calculator",
    Calendar => "calendar",
    Check => "check",
    ChevronDown => "chevron-down",
    ChevronLeft => "chevron-left",
    ChevronUp => "chevron-up",
    Clipboard => "clipboard",
    Coffee => "coffee",
    Cpu => "cpu",
    Delete => "delete",
    Download => "download",
    Factory => "factory",
    Flame => "flame",
    FlaskConical => "flask-conical",
    Folder => "folder",
    Gauge => "gauge",
    Globe => "globe",
    Hand => "hand",
    HeartPulse => "heart-pulse",
    History => "history",
    Landmark => "landmark",
    LayoutGrid => "layout-grid",
    Lightbulb => "lightbulb",
    Link => "link",
    Minus => "minus",
    NotebookPen => "notebook-pen",
    Pause => "pause",
    Pin => "pin",
    Play => "play",
    Plus => "plus",
    Power => "power",
    Rocket => "rocket",
    RotateCcw => "rotate-ccw",
    Scale => "scale",
    Scroll => "scroll",
    Search => "search",
    Settings => "settings",
    Ship => "ship",
    Shuffle => "shuffle",
    SlidersVertical => "sliders-vertical",
    TextCursorInput => "text-cursor-input",
    TextQuote => "text-quote",
    Timer => "timer",
    TriangleAlert => "triangle-alert",
    Type => "type",
    Undo2 => "undo-2",
    Volume2 => "volume-2",
    X => "x",
    Zap => "zap",
}

/// `icon` drawn `px` pixels square in `color` (a Mac template image only needs its shape: any colour will do).
pub fn icon(icon: Icon, px: u32, color: [u8; 3]) -> Image {
    paint::render(&icon.svg().replace("currentColor", &paint::hex(color)), px, px)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_draws_at_16_px_in_its_colour() {
        let amber = [0xff, 0xb3, 0x40];
        for &i in Icon::ALL {
            let img = icon(i, 16, amber);
            assert_eq!((img.w, img.h), (16, 16));
            let px = img.rgba.as_chunks::<4>().0;
            let opaque: Vec<&[u8; 4]> = px.iter().filter(|p| p[3] == 255).collect();
            assert!(px.iter().filter(|p| p[3] > 0).count() > 16, "{} draws nothing", i.name());
            assert!(opaque.iter().all(|p| p[..3] == amber), "{} is not drawn in its colour", i.name());
        }
    }
}
