//! Groups: found groups as banners in their tier's colour on top, the remaining words in rows of four, then a lane
//! for the notice ("One away") and under it the mistakes left and shuffle, deselect and submit.

use super::*;
use crate::games::groups::{Groups, Guess, MISTAKES};

pub(super) const H: f32 = 512.0;
const ROW_H: f32 = 60.0;
const GAP: f32 = 8.0;
const COLUMN: f32 = (INNER - 3.0 * GAP) / 4.0;
const GRID_BOTTOM: f32 = TOP + 4.0 * ROW_H + 3.0 * GAP;
/// Between the last row and the bar: the notice's capsule with `GAP` clear above and below it, so it never
/// touches a word or a button.
const NOTICE_LANE: f32 = GAP + TOAST_H + GAP;
const BAR_Y: f32 = GRID_BOTTOM + NOTICE_LANE;
const BAR_H: f32 = 36.0;

/// A group's fill and title colour by its place in the board: blue the plainest, then green, yellow, amber.
fn tier(group: usize) -> (Color, Color) {
    [(BLUE_FILL, BLUE), (GREEN_FILL, GREEN), (YELLOW_FILL, YELLOW), (AMBER_FILL, AMBER)][group.min(3)]
}

impl Session {
    pub(super) fn groups(&self, s: &mut Scene, g: &Groups) {
        let row_y = |row: usize| TOP + row as f32 * (ROW_H + GAP);
        for (row, &group) in g.solved().iter().enumerate() {
            let (fill, ink) = tier(group);
            let y = row_y(row);
            s.fill(PAD, y, INNER, ROW_H, R_MENU, fill);
            let title = g.board()[group].title.to_uppercase();
            s.text(title, PAD, y + 11.0, INNER, 16.0, Style { weight: Weight::SemiBold, ..CAPS }, ink, Align::Center);
            s.text(g.board()[group].words.join(", "), PAD + 8.0, y + 30.0, INNER - 16.0, 20.0, SMALL, SECONDARY, Align::Center);
        }
        let words = g.words();
        for (i, word) in words.iter().enumerate() {
            let picked = g.is_picked(i);
            let x = PAD + (i % 4) as f32 * (COLUMN + GAP) + if picked { self.shake() } else { 0.0 };
            let y = row_y(g.solved().len() + i / 4);
            let action = Action::Word(i);
            s.fill(x, y, COLUMN, ROW_H, R_MENU, if picked { ACTION } else if self.hot(action) { SURFACE_HOVER } else { SURFACE });
            if !picked {
                s.stroke(x, y, COLUMN, ROW_H, R_MENU, 1.0, Color::white(0.05));
            }
            let style = Style { size: 13.0, weight: Weight::SemiBold, line: 18.0, tabular: false, caps: true };
            s.text(*word, x + 4.0, y, COLUMN - 8.0, ROW_H, style, if picked { INK } else { TEXT }, Align::Center);
            if self.keys && self.cursor == i {
                s.ring(x, y, COLUMN, ROW_H, R_MENU);
            }
            s.hit(x, y, COLUMN, ROW_H, action);
        }

        // Under the grid: what is left to lose on the left, the three actions on the right.
        if g.over() {
            let text = match (g.won(), g.mistakes()) {
                (true, 0) => "Solved without a mistake".to_string(),
                (true, 1) => "Solved with 1 mistake".to_string(),
                (true, n) => format!("Solved with {n} mistakes"),
                (false, _) => format!("Out of guesses: {} of 4 found", g.found()),
            };
            s.text(text, PAD, BAR_Y, INNER, BAR_H, LABEL, if g.won() { GREEN } else { TERTIARY }, Align::Left);
        } else {
            s.text("Mistakes", PAD, BAR_Y, 80.0, BAR_H, LABEL, TERTIARY, Align::Left);
            let x0 = PAD + LABEL.width("Mistakes").ceil() + 10.0;
            for i in 0..MISTAKES as usize {
                let used = i < g.mistakes() as usize;
                s.fill(x0 + i as f32 * 14.0, BAR_Y + 14.0, 8.0, 8.0, 4.0, if used { SURFACE_HOVER } else { SECONDARY });
            }
            let submit_w = (BUTTON.width("Submit") + 32.0).ceil();
            let deselect_w = (BUTTON.width("Deselect") + 32.0).ceil();
            let submit_x = W - PAD - submit_w;
            let deselect_x = submit_x - 8.0 - deselect_w;
            self.primary_button(s, submit_x, BAR_Y, submit_w, BAR_H, "Submit", Action::Submit, g.picked().len() == 4);
            self.quiet_button(s, deselect_x, BAR_Y, deselect_w, BAR_H, "Deselect", Action::Deselect, !g.picked().is_empty());
            self.icon_button(s, deselect_x - 8.0 - 32.0, BAR_Y + 2.0, 32.0, Icon::Shuffle, Action::Shuffle, true, false);
        }
        self.toast(s, GRID_BOTTOM + NOTICE_LANE / 2.0);
    }

    pub(super) fn groups_act(&mut self, action: Action) -> bool {
        let Game::Groups(g) = &mut self.game else { return false };
        match action {
            Action::Word(i) => {
                let ok = g.toggle(i);
                if i < g.words().len() {
                    self.cursor = i;
                }
                ok
            }
            Action::Shuffle => {
                g.shuffle();
                true
            }
            Action::Deselect => {
                let any = !g.picked().is_empty();
                g.deselect();
                any
            }
            Action::Submit => {
                let guess = g.submit();
                let left = g.words().len();
                match guess {
                    Guess::Incomplete => return false,
                    Guess::Correct(_) => self.cursor = self.cursor.min(left.saturating_sub(1)),
                    Guess::Repeated => self.say("Already tried"),
                    Guess::OneAway | Guess::Wrong => {
                        self.shake_ms = SHAKE_MS;
                        if guess == Guess::OneAway && left > 0 {
                            self.say("One away");
                        }
                        self.cursor = self.cursor.min(left.saturating_sub(1));
                    }
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn groups_key(&mut self, key: Key) -> Outcome {
        let Game::Groups(g) = &self.game else { return Outcome::None };
        let n = g.words().len() as isize;
        let cursor = self.cursor;
        let moved = |by: isize| -> usize { (cursor as isize + by).clamp(0, (n - 1).max(0)) as usize };
        let action = match key {
            Key::Left => return self.cursor_to(moved(-1)),
            Key::Right => return self.cursor_to(moved(1)),
            Key::Up => return self.cursor_to(moved(-4)),
            Key::Down => return self.cursor_to(moved(4)),
            Key::Space => Action::Word(cursor),
            Key::Enter if self.finished() => return self.enter_proceeds(),
            Key::Enter => Action::Submit,
            Key::Backspace => Action::Deselect,
            Key::Char('s' | 'S') => Action::Shuffle,
            _ => return Outcome::None,
        };
        self.play(action)
    }

    /// Put the keyboard's cursor on `i`.
    pub(super) fn cursor_to(&mut self, i: usize) -> Outcome {
        self.cursor = i;
        Outcome::Redraw
    }
}
