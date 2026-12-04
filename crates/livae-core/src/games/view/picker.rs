//! What the evening note shows of the games: one card for the day's three rounds, and a quiet "All drills" over it.

use super::*;
use crate::games::sharp::{Card, ROUNDS};

const LABEL_H: f32 = 28.0;
const CARD_H: f32 = 76.0;

/// The height in the note: the label's line, then the card.
pub const PICKER_HEIGHT: f32 = LABEL_H + CARD_H;

/// The card and its line, `width` wide, from their own top left. `hover` is what the pointer is on, `cursor` what the
/// keyboard is on.
pub fn picker(width: f32, today: &Card, hover: Option<Place>, cursor: Option<Place>) -> Scene {
    let mut s = Scene::new(width, PICKER_HEIGHT);
    s.text("Today's game", 0.0, 0.0, 200.0, 20.0, LABEL, SECONDARY, Align::Left);
    let all = "All drills";
    let w = LABEL.width(all).ceil();
    s.text(all, width - w - 1.0, 0.0, w + 1.0, 20.0, LABEL, if hover == Some(Place::Drills) { TEXT } else { TERTIARY }, Align::Right);
    if cursor == Some(Place::Drills) {
        s.ring(width - w - 4.0, 0.0, w + 8.0, 20.0, 6.0);
    }
    s.hit(width - w - 12.0, 0.0, w + 12.0, LABEL_H, Action::Open(Place::Drills));

    let y = LABEL_H;
    s.fill(0.0, y, width, CARD_H, R_PANEL, if hover == Some(Place::Sharp) { SURFACE_STRONG } else { SURFACE_HOVER });
    s.stroke(0.0, y, width, CARD_H, R_PANEL, 1.0, if hover == Some(Place::Sharp) { Color::white(0.22) } else { LINE_STRONG });
    let done = today.score.is_some();
    let disc = 44.0;
    s.fill(16.0, y + 16.0, disc, disc, disc / 2.0, if done { GREEN_FILL } else { ACTION });
    s.icon(if done { Icon::Check } else { Icon::Crosshair }, 28.0, y + 28.0, 20.0, if done { GREEN } else { INK });
    s.text("Daily Sharp", 76.0, y + 14.0, 240.0, 24.0, Style::new(17.0, Weight::Medium, 24.0), TEXT, Align::Left);
    let line = match (today.score, today.played) {
        (Some(score), _) => format!("{} points today", run::signed(score)),
        (None, 0) => format!("{ROUNDS} rounds, 3 min"),
        (None, n) => format!("{n} of {ROUNDS} rounds played"),
    };
    s.text(line, 76.0, y + 39.0, 240.0, 22.0, BODY.figures(), SECONDARY, Align::Left);

    // Calibration over eight weeks, once there is something to say: 100 is the dashed line at the top.
    if let Some(now) = today.calibration {
        let (w, x) = (112.0, width - 20.0 - 112.0);
        s.text("Calibration", x - 100.0, y + 14.0, 84.0, 24.0, SMALL, TERTIARY, Align::Right);
        s.text(now.to_string(), x - 100.0, y + 37.0, 84.0, 24.0, Style::new(17.0, Weight::Medium, 24.0).figures(), TEXT, Align::Right);
        for k in 0..14 {
            s.line(x + k as f32 * 8.0, y + 18.0, x + k as f32 * 8.0 + 4.0, y + 18.0, 1.0, Color::white(0.22));
        }
        s.trend(x, y + 18.0, w, 38.0, &today.trend, (60.0, 100.0), if now >= 90 { GREEN } else { AMBER });
    }
    if cursor == Some(Place::Sharp) {
        s.ring(0.0, y, width, CARD_H, R_PANEL);
    }
    s.hit(0.0, y, width, CARD_H, Action::Open(Place::Sharp));
    s
}

/// Where an arrow key goes: up or right to "All drills", down or left to the card.
pub fn picker_step(dx: isize, dy: isize) -> Place {
    if dy < 0 || dx > 0 { Place::Drills } else { Place::Sharp }
}
