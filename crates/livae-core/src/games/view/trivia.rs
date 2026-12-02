//! Trivia: the question, four answers as rows with the lit lane on the one chosen, a check or a cross once
//! answered, and under a fading hairline why the right answer matters.

use super::*;
use crate::games::trivia::{Trivia, OPTIONS, ROUNDS};

pub(super) const H: f32 = 588.0;
const ROWS_Y: f32 = TOP + 108.0;
const ROW_H: f32 = 48.0;
const WHY_Y: f32 = ROWS_Y + OPTIONS as f32 * ROW_H + 16.0;

impl Session {
    pub(super) fn trivia(&self, s: &mut Scene, g: &Trivia) {
        let q = g.question();
        let done: Vec<Color> = (0..g.round()).map(|_| SECONDARY).collect();
        self.pips(s, TOP, ROUNDS, g.round(), &done);
        s.text(q.topic.label().to_uppercase(), W / 2.0, TOP, INNER / 2.0, 20.0, CAPS, TERTIARY, Align::Right);
        s.paragraph(q.q, PAD, TOP + 36.0, INNER, 56.0, TITLE, TEXT, Align::Left);

        let answered = g.picked();
        let correct = g.correct();
        for (i, option) in g.options().into_iter().enumerate() {
            let y = ROWS_Y + i as f32 * ROW_H;
            let action = Action::Answer(i);
            // The lane lies on the row under the pointer or the keyboard, and stays on the one that was chosen.
            let lit = match answered {
                Some(picked) => picked == i,
                None => self.hot(action) || (self.keys && self.cursor == i),
            };
            if lit {
                s.items.push(Item::Lane { x: 0.0, y, w: W - 8.0, h: ROW_H });
            }
            let color = match answered {
                Some(_) if i == correct || lit => Color::white(1.0),
                Some(_) => TERTIARY,
                None if lit => Color::white(1.0),
                None => SECONDARY,
            };
            s.text(option, PAD, y, INNER - 32.0, ROW_H, ROW, color, Align::Left);
            if let Some(picked) = answered {
                if i == correct {
                    s.icon(Icon::Check, W - PAD - 16.0, y + 16.0, 16.0, GREEN);
                } else if i == picked {
                    s.icon(Icon::X, W - PAD - 16.0, y + 16.0, 16.0, RED);
                }
            } else {
                s.hit(0.0, y, W, ROW_H, action);
            }
        }
        self.why(s, WHY_Y, Icon::Lightbulb, None, if answered.is_some() { q.why } else { "" }, true);
    }

    pub(super) fn trivia_act(&mut self, action: Action) -> bool {
        let Game::Trivia(g) = &mut self.game else { return false };
        match action {
            Action::Answer(i) => {
                let ok = g.pick(i).is_some();
                if ok {
                    self.cursor = i;
                }
                ok
            }
            _ => false,
        }
    }

    pub(super) fn trivia_key(&mut self, key: Key) -> Outcome {
        let Game::Trivia(g) = &self.game else { return Outcome::None };
        let answered = g.picked().is_some();
        let cursor = self.cursor;
        let action = match key {
            Key::Enter | Key::Space if answered => return self.enter_proceeds(),
            Key::Up if !answered => return self.cursor_to(cursor.saturating_sub(1)),
            Key::Down if !answered => return self.cursor_to((cursor + 1).min(OPTIONS - 1)),
            Key::Char(c @ '1'..='4') => Action::Answer(c as usize - '1' as usize),
            Key::Char(c @ ('a'..='d' | 'A'..='D')) => Action::Answer(c.to_ascii_lowercase() as usize - 'a' as usize),
            Key::Enter | Key::Space => Action::Answer(cursor),
            _ => return Outcome::None,
        };
        self.play(action)
    }
}
