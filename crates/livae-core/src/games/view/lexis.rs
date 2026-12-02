//! Lexis: six rows of five tiles and a keyboard that remembers each letter's best mark. Typing on the real
//! keyboard does the same as pressing the keys drawn here.

use super::*;
use crate::games::lexis::{Entered, Lexis, Mark, LETTERS, TRIES};

pub(super) const H: f32 = 678.0;
const TILE: f32 = 52.0;
const GAP: f32 = 6.0;
const KEYS_Y: f32 = TOP + TRIES as f32 * TILE + (TRIES - 1) as f32 * GAP + 24.0;
const KEY: f32 = 44.0;
const WIDE_KEY: f32 = 68.0;
const ROWS: [&str; 3] = ["QWERTYUIOP", "ASDFGHJKL", "+ZXCVBNM-"];

/// A marked letter's fill, text and edge: muted green in place, muted amber elsewhere, grey when absent.
fn marked(mark: Mark) -> (Color, Color, Option<Color>) {
    match mark {
        Mark::Correct => (Color::rgb([0x21, 0x45, 0x2d]), Color::rgb([0xd6, 0xf7, 0xe0]), Some(GREEN.alpha(0.28))),
        Mark::Present => (Color::rgb([0x46, 0x36, 0x1e]), Color::rgb([0xff, 0xe2, 0xbf]), Some(AMBER.alpha(0.24))),
        Mark::Absent => (Color::white(0.04), Color::rgb([0x6c, 0x6f, 0x75]), None),
    }
}

impl Session {
    pub(super) fn lexis(&self, s: &mut Scene, g: &Lexis) {
        let x0 = (W - (LETTERS as f32 * TILE + (LETTERS - 1) as f32 * GAP)) / 2.0;
        let letter = Style::new(22.0, Weight::SemiBold, 28.0);
        for row in 0..TRIES {
            let y = TOP + row as f32 * (TILE + GAP);
            let typing = row == g.rows().len() && !g.over();
            let dx = if typing { self.shake() } else { 0.0 };
            for col in 0..LETTERS {
                let x = x0 + col as f32 * (TILE + GAP) + dx;
                match g.rows().get(row) {
                    Some((word, marks)) => {
                        let (fill, ink, edge) = marked(marks[col]);
                        s.fill(x, y, TILE, TILE, R_CONTROL, fill);
                        if let Some(edge) = edge {
                            s.stroke(x, y, TILE, TILE, R_CONTROL, 1.0, edge);
                        }
                        s.text(word[col..col + 1].to_string(), x, y, TILE, TILE, letter, ink, Align::Center);
                    }
                    None => {
                        let typed = if typing { g.typing().get(col..col + 1) } else { None };
                        s.stroke(x, y, TILE, TILE, R_CONTROL, 1.0, if typed.is_some() { Color::white(0.42) } else { LINE_STRONG });
                        if let Some(c) = typed {
                            s.text(c.to_string(), x, y, TILE, TILE, letter, TEXT, Align::Center);
                        }
                    }
                }
            }
        }

        // The keyboard: ten, nine, then Enter, seven and the delete key.
        for (r, keys) in ROWS.iter().enumerate() {
            let y = KEYS_Y + r as f32 * (KEY + GAP);
            let wide = keys.chars().filter(|c| !c.is_ascii_alphabetic()).count() as f32;
            let n = keys.chars().count() as f32;
            let total = (n - wide) * KEY + wide * WIDE_KEY + (n - 1.0) * GAP;
            let mut x = ((W - total) / 2.0).round();
            for c in keys.chars() {
                let (w, action) = match c {
                    '+' => (WIDE_KEY, Action::Enter),
                    '-' => (WIDE_KEY, Action::Erase),
                    c => (KEY, Action::Letter(c)),
                };
                let hot = self.hot(action) && !g.over();
                match g.key(c).filter(|_| c.is_ascii_alphabetic()) {
                    Some(Mark::Absent) => {
                        s.stroke(x, y, w, KEY, R_CONTROL, 1.0, Color::white(0.04));
                        s.text(c.to_string(), x, y, w, KEY, BUTTON, Color::rgb([0x55, 0x58, 0x5e]), Align::Center);
                    }
                    Some(mark) => {
                        let (fill, ink, edge) = marked(mark);
                        s.fill(x, y, w, KEY, R_CONTROL, fill);
                        if let Some(edge) = edge {
                            s.stroke(x, y, w, KEY, R_CONTROL, 1.0, edge);
                        }
                        s.text(c.to_string(), x, y, w, KEY, BUTTON, ink, Align::Center);
                    }
                    None => {
                        s.fill(x, y, w, KEY, R_CONTROL, if hot { SURFACE_HOVER } else { SURFACE });
                        match c {
                            '+' => s.text("Enter", x, y, w, KEY, Style { weight: Weight::Medium, ..SMALL }, TEXT, Align::Center),
                            '-' => s.icon(Icon::Delete, x + (w - 18.0) / 2.0, y + 13.0, 18.0, TEXT),
                            c => s.text(c.to_string(), x, y, w, KEY, BUTTON, TEXT, Align::Center),
                        }
                    }
                }
                if !g.over() {
                    s.hit(x, y, w, KEY, action);
                }
                x += w + GAP;
            }
        }

        // Over the board's top: what was wrong with the try, or the word once all six missed.
        if g.over() && !g.won() {
            let w = (BUTTON.width(g.answer()) + 0.05 * 14.0 * LETTERS as f32 + 28.0).ceil();
            let x = ((W - w) / 2.0).round();
            s.fill(x, PAD, w, 28.0, 14.0, ACTION);
            s.text(g.answer(), x, PAD, w, 28.0, Style { caps: true, ..BUTTON }, INK, Align::Center);
        } else {
            self.toast(s, PAD + 14.0);
        }
    }

    pub(super) fn lexis_act(&mut self, action: Action) -> bool {
        let Game::Lexis(g) = &mut self.game else { return false };
        match action {
            Action::Letter(c) => g.letter(c),
            Action::Erase => g.backspace(),
            Action::Enter => {
                let entered = g.enter();
                match entered {
                    Entered::Short => self.say("Not enough letters"),
                    Entered::Unknown => self.say("Not in the word list"),
                    Entered::Closed => return false,
                    Entered::Marked | Entered::Won | Entered::Lost => return true,
                }
                self.shake_ms = SHAKE_MS;
                true
            }
            _ => false,
        }
    }

    pub(super) fn lexis_key(&mut self, key: Key) -> Outcome {
        let action = match key {
            Key::Char(c) if c.is_ascii_alphabetic() => Action::Letter(c.to_ascii_uppercase()),
            Key::Backspace => Action::Erase,
            Key::Enter if self.finished() => return self.enter_proceeds(),
            Key::Enter => Action::Enter,
            _ => return Outcome::None,
        };
        self.play(action)
    }
}
