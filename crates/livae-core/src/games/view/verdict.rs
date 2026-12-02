//! Verdict: two cards side by side with "or" between them. A press reveals both values, marks the pick right or
//! wrong, and draws the gap: two bars for sizes, two points on a line for years.

use super::*;
use crate::games::verdict::{Kind, Verdict, ROUNDS};

pub(super) const H: f32 = 644.0;
const CARDS_Y: f32 = TOP + 84.0;
const CARD_W: f32 = (INNER - 12.0) / 2.0;
const CARD_H: f32 = 196.0;
const GAP_Y: f32 = CARDS_Y + CARD_H + 16.0;
const WHY_Y: f32 = GAP_Y + 56.0 + 20.0;

impl Session {
    pub(super) fn verdict(&self, s: &mut Scene, g: &Verdict) {
        let duel = g.duel();
        let colors: Vec<Color> = g.results().iter().map(|right| if *right { GREEN } else { AMBER }).collect();
        // A finished round's pip shows how it went; the one being played is white until answered.
        self.pips(s, TOP, ROUNDS, g.round(), &colors);
        let streak = g.streak().to_string();
        let sw = BODY_STRONG.figures().width(&streak).ceil();
        s.text(streak, W - PAD - sw - 1.0, TOP, sw + 1.0, 20.0, BODY_STRONG.figures(), TEXT, Align::Right);
        s.icon(Icon::Flame, W - PAD - sw - 24.0, TOP + 2.0, 16.0, if g.streak() >= 2 { AMBER } else { TERTIARY });

        s.text(duel.q, PAD, TOP + 36.0, INNER, 28.0, TITLE, TEXT, Align::Center);

        let revealed = g.picked().is_some();
        let winner = g.winner();
        for (i, side) in g.sides().into_iter().enumerate() {
            let x = PAD + i as f32 * (CARD_W + 12.0);
            let action = Action::Side(i);
            let picked = g.picked() == Some(i);
            let won = revealed && i == winner;
            if picked {
                s.glow(x, CARDS_Y, CARD_W, CARD_H, R_PANEL, if won { GREEN } else { AMBER }, 1.2);
            }
            s.fill(x, CARDS_Y, CARD_W, CARD_H, R_PANEL, if !revealed && self.hot(action) { SURFACE_HOVER } else { SURFACE });
            if picked {
                s.stroke(x, CARDS_Y, CARD_W, CARD_H, R_PANEL, 1.5, if won { GREEN } else { AMBER });
            } else {
                s.stroke(x, CARDS_Y, CARD_W, CARD_H, R_PANEL, 1.0, Color::white(0.06));
            }
            // The side's topic, in a small round chip.
            s.fill(x + 16.0, CARDS_Y + 16.0, 36.0, 36.0, 18.0, SURFACE);
            s.stroke(x + 16.0, CARDS_Y + 16.0, 36.0, 36.0, 18.0, 1.0, Color::white(0.06));
            s.icon(side.topic.icon(), x + 25.0, CARDS_Y + 25.0, 18.0, SECONDARY);
            if picked {
                let mark = if won { GREEN } else { AMBER };
                s.fill(x + CARD_W - 40.0, CARDS_Y + 16.0, 24.0, 24.0, 12.0, mark);
                s.icon(if won { Icon::Check } else { Icon::X }, x + CARD_W - 35.0, CARDS_Y + 21.0, 14.0, INK);
            }
            let dim = revealed && !picked;
            s.text(side.title, x + 16.0, CARDS_Y + 66.0, CARD_W - 32.0, 22.0, Style::new(17.0, Weight::Medium, 22.0), if dim { TEXT.alpha(0.78) } else { TEXT }, Align::Left);
            s.text(side.sub, x + 16.0, CARDS_Y + 90.0, CARD_W - 32.0, 20.0, LABEL, TERTIARY, Align::Left);

            // The value: three dashes until the reveal.
            let (vx, vy, vw) = (x + 16.0, CARDS_Y + CARD_H - 60.0, CARD_W - 32.0);
            let value = Style::new(22.0, Weight::Medium, 28.0).figures();
            if !revealed {
                s.fill(vx, vy, vw, 44.0, 8.0, Color::black(0.30));
                s.stroke(vx, vy, vw, 44.0, 8.0, 1.0, Color::white(0.05));
                for k in 0..3 {
                    s.fill(vx + 12.0 + k as f32 * 18.0, vy + 20.5, 12.0, 3.0, 1.5, Color::white(0.14));
                }
            } else if won {
                s.fill(vx, vy, vw, 44.0, 8.0, Color::rgb([0x1c, 0x3a, 0x26]));
                s.stroke(vx, vy, vw, 44.0, 8.0, 1.0, GREEN.alpha(0.30));
                s.text(side.shown, vx + 12.0, vy, vw - 24.0, 44.0, value, Color::rgb([0xd6, 0xf7, 0xe0]), Align::Left);
            } else {
                s.fill(vx, vy, vw, 44.0, 8.0, Color::black(0.30));
                s.stroke(vx, vy, vw, 44.0, 8.0, 1.0, Color::white(0.05));
                s.text(side.shown, vx + 12.0, vy, vw - 24.0, 44.0, value, TERTIARY, Align::Left);
            }
            if self.keys && self.cursor == i && !revealed {
                s.ring(x, CARDS_Y, CARD_W, CARD_H, R_PANEL);
            }
            if !revealed {
                s.hit(x, CARDS_Y, CARD_W, CARD_H, action);
            }
        }
        // "or", on the seam between the cards.
        let (ox, oy) = (W / 2.0 - 16.0, CARDS_Y + CARD_H / 2.0 - 16.0);
        s.fill(ox, oy, 32.0, 32.0, 16.0, Color::rgb([0x0b, 0x0b, 0x0c]));
        s.stroke(ox, oy, 32.0, 32.0, 16.0, 1.0, LINE_STRONG);
        s.text("or", ox, oy, 32.0, 32.0, CAPTION, TERTIARY, Align::Center);

        if revealed {
            s.text(duel.gap(), PAD, GAP_Y, INNER * 0.65, 20.0, Style { weight: Weight::Medium, ..LABEL }.figures(), TEXT, Align::Left);
            s.text(duel.axis, PAD + INNER * 0.5, GAP_Y, INNER * 0.5, 20.0, LABEL, TERTIARY, Align::Right);
            let (left, right) = g.picture();
            match duel.kind {
                Kind::Larger => {
                    for (i, share) in [left, right].into_iter().enumerate() {
                        let y = GAP_Y + 28.0 + i as f32 * 14.0;
                        s.fill(PAD, y, INNER, 6.0, 3.0, Color::white(0.06));
                        s.fill(PAD, y, (INNER * share).max(6.0), 6.0, 3.0, if i == winner { GREEN } else { TEXT.alpha(0.55) });
                    }
                }
                Kind::Earlier => {
                    // A line of time: the earlier point in green, the stretch between them, each value under its point.
                    let y = GAP_Y + 34.0;
                    s.line(PAD, y, W - PAD, y, 2.0, Color::white(0.14));
                    let xs = [PAD + left * INNER, PAD + right * INNER];
                    s.line(xs[winner], y, xs[1 - winner], y, 2.0, GREEN.alpha(0.8));
                    for (i, x) in xs.into_iter().enumerate() {
                        s.fill(x - 8.0, y - 8.0, 16.0, 16.0, 8.0, Color::black(0.55));
                        s.fill(x - 5.0, y - 5.0, 10.0, 10.0, 5.0, if i == winner { GREEN } else { TEXT });
                        s.text(g.sides()[i].shown, x - 70.0, y + 8.0, 140.0, 14.0, CAPTION.figures(), TERTIARY, Align::Center);
                    }
                }
            }
        }
        self.why(s, WHY_Y, Icon::Lightbulb, None, if revealed { duel.why } else { "" }, true);
    }

    pub(super) fn verdict_act(&mut self, action: Action) -> bool {
        let Game::Verdict(g) = &mut self.game else { return false };
        match action {
            Action::Side(i) => {
                let ok = g.pick(i).is_some();
                if ok {
                    self.cursor = i;
                }
                ok
            }
            _ => false,
        }
    }

    pub(super) fn verdict_key(&mut self, key: Key) -> Outcome {
        let Game::Verdict(g) = &self.game else { return Outcome::None };
        let answered = g.picked().is_some();
        let action = match key {
            Key::Enter | Key::Space if answered => return self.enter_proceeds(),
            // The arrows answer at once: left card, right card.
            Key::Left | Key::Char('1') => Action::Side(0),
            Key::Right | Key::Char('2') => Action::Side(1),
            Key::Enter | Key::Space => Action::Side(self.cursor.min(1)),
            _ => return Outcome::None,
        };
        self.play(action)
    }
}
