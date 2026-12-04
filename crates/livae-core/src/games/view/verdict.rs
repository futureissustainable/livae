//! Verdict: the two sides next to each other with "or" between them, and the four reasons under them, which wake up
//! once a side is picked.

use super::run::{BODY_Y, Q_Y, ROW_Y};
use super::*;
use crate::games::sharp::Drill;
use crate::games::verdict::{Reason, Verdict, ART};

const REASON_W: f32 = 120.0;
const REASON_H: f32 = 48.0;

impl Session {
    pub(super) fn verdict(&self, s: &mut Scene, g: &Verdict) {
        let duel = g.duel();
        let answer = g.answer();
        let asks = if g.picked().is_some() && answer.is_none() { "What makes it stronger?" } else { duel.q };
        s.text(asks, PAD, Q_Y, INNER, 28.0, TITLE, TEXT, Align::Left);

        let (w, h) = ART;
        for side in 0..2 {
            let x = PAD + side as f32 * (INNER - w);
            let action = Action::Side(side);
            let (picked, won) = (g.picked() == Some(side), g.winner() == side);
            s.fill(x, BODY_Y, w, h, R_PANEL, if answer.is_none() && self.hot(action) { SURFACE_HOVER } else { SURFACE });
            let mut art = Scene::new(w, h);
            (duel.art)(&mut art, won);
            s.items.extend(art.items.into_iter().map(|i| i.moved(x, BODY_Y)));
            if answer.is_some() && !won {
                s.fill(x, BODY_Y, w, h, R_PANEL, Color::black(0.5));
            }
            match (answer, picked) {
                (Some(_), _) if won => {
                    s.glow(x, BODY_Y, w, h, R_PANEL, GREEN, 1.2);
                    s.stroke(x, BODY_Y, w, h, R_PANEL, 1.5, GREEN);
                }
                (Some(_), true) => s.stroke(x, BODY_Y, w, h, R_PANEL, 1.5, AMBER),
                (None, true) => s.stroke(x, BODY_Y, w, h, R_PANEL, 1.5, Color::white(1.0)),
                _ => s.stroke(x, BODY_Y, w, h, R_PANEL, 1.0, Color::white(0.08)),
            }
            if answer.is_some() && picked {
                let mark = if won { GREEN } else { AMBER };
                s.fill(x + w - 36.0, BODY_Y + 12.0, 24.0, 24.0, 12.0, mark);
                s.icon(if won { Icon::Check } else { Icon::X }, x + w - 31.0, BODY_Y + 17.0, 14.0, INK);
            }
            if answer.is_none() {
                s.hit(x, BODY_Y, w, h, action);
            }
        }
        let (ox, oy) = (W / 2.0 - 16.0, BODY_Y + h / 2.0 - 16.0);
        s.fill(ox, oy, 32.0, 32.0, 16.0, Color::rgb([0x0b, 0x0b, 0x0c]));
        s.stroke(ox, oy, 32.0, 32.0, 16.0, 1.0, LINE_STRONG);
        s.text("or", ox, oy, 32.0, 32.0, SMALL, SECONDARY, Align::Center);

        let ready = g.picked().is_some() && answer.is_none();
        for (i, reason) in Reason::ALL.into_iter().enumerate() {
            let x = PAD + i as f32 * (REASON_W + 8.0);
            let y = ROW_Y + 4.0;
            let action = Action::Reason(reason);
            let (right, said) = (answer.is_some() && duel.reason == reason, answer.is_some() && g.reason() == Some(reason));
            let (fill, edge, ink) = if right {
                (GREEN_FILL, GREEN.alpha(0.4), GREEN)
            } else if said {
                (AMBER_FILL, AMBER.alpha(0.4), AMBER)
            } else if ready {
                (if self.hot(action) { SURFACE_STRONG } else { SURFACE_HOVER }, Color::white(0.08), TEXT)
            } else {
                (SURFACE, Color::white(0.04), TEXT.alpha(0.4))
            };
            s.fill(x, y, REASON_W, REASON_H, REASON_H / 2.0, fill);
            s.stroke(x, y, REASON_W, REASON_H, REASON_H / 2.0, 1.0, edge);
            s.text(reason.title(), x, y, REASON_W, REASON_H, BUTTON, ink, Align::Center);
            if ready {
                if self.keys && self.cursor == i {
                    s.ring(x, y, REASON_W, REASON_H, REASON_H / 2.0);
                }
                s.hit(x, y, REASON_W, REASON_H, action);
            }
        }
        if answer.is_some() {
            self.reveal(s, duel.why.0, duel.why.1);
        }
    }

    /// First a side (left and right, or 1 and 2), then a reason (the arrows and Enter, or 1 to 4). Up and down change the side.
    pub(super) fn verdict_key(&mut self, key: Key) -> Option<Action> {
        let Game::Run(run) = &self.game else { return None };
        let Drill::Verdict(g) = &run.drill else { return None };
        if g.picked().is_none() {
            self.cursor = 0;
            return match key {
                Key::Left | Key::Char('1') => Some(Action::Side(0)),
                Key::Right | Key::Char('2') => Some(Action::Side(1)),
                _ => None,
            };
        }
        let other = 1 - g.picked().unwrap_or(0);
        let last = Reason::ALL.len() - 1;
        match key {
            Key::Char(c @ '1'..='4') => return Some(Action::Reason(Reason::ALL[c as usize - '1' as usize])),
            Key::Enter | Key::Space => return Some(Action::Reason(Reason::ALL[self.cursor.min(last)])),
            Key::Up | Key::Down | Key::Backspace => return Some(Action::Side(other)),
            Key::Left => self.cursor = self.cursor.saturating_sub(1),
            Key::Right => self.cursor = (self.cursor + 1).min(last),
            _ => {}
        }
        None
    }
}
