//! Dial: the question, a large readout, and a ruler of fine ticks with a needle to drag. Locking drops the truth
//! on the ruler in green, brackets the distance, and shows what the number means.

use super::*;
use crate::games::dial::{Dial, ROUNDS};

pub(super) const H: f32 = 684.0;
const READOUT_Y: f32 = TOP + 112.0;
const WELL_Y: f32 = TOP + 214.0;
const WELL_H: f32 = 114.0;
const RULER_X: f32 = PAD + 20.0;
const RULER_W: f32 = INNER - 40.0;
const RULER_Y: f32 = WELL_Y + 8.0;
const RULER_H: f32 = 96.0;
const CONTROLS_Y: f32 = WELL_Y + WELL_H + 20.0;
const WHY_Y: f32 = CONTROLS_Y + 44.0 + 20.0;

/// A round's colour by its points: 80 and up green, 40 and up amber, less red.
fn scored(points: u32) -> Color {
    if points >= 80 {
        GREEN
    } else if points >= 40 {
        AMBER
    } else {
        RED
    }
}

impl Session {
    pub(super) fn dial(&self, s: &mut Scene, g: &Dial) {
        let p = g.prompt();
        let colors: Vec<Color> = g.points().iter().map(|pts| scored(*pts)).collect();
        self.pips(s, TOP, ROUNDS, g.round(), &colors);
        let total = g.total().to_string();
        let of = format!(" / {}", ROUNDS as u32 * 100);
        let of_w = LABEL.figures().width(&of).ceil();
        s.text(of, W - PAD - of_w, TOP, of_w + 1.0, 20.0, LABEL.figures(), TERTIARY, Align::Right);
        s.text(total, W - PAD - of_w - 60.0, TOP, 60.0, 20.0, Style { weight: Weight::Medium, ..LABEL }.figures(), TEXT, Align::Right);

        s.paragraph(p.q, PAD, TOP + 36.0, INNER, 56.0, TITLE, TEXT, Align::Left);

        // The readout: the needle's value while guessing, the truth once locked, the unit small beside it.
        let shown = p.format(if g.locked() { p.answer } else { g.value() });
        let unit = Style::new(20.0, Weight::Medium, 28.0);
        let (nw, uw) = (FIGURE.width(&shown).ceil(), if p.unit.is_empty() { 0.0 } else { unit.width(p.unit).ceil() + 8.0 });
        let x = ((W - nw - uw) / 2.0).round();
        s.text(shown, x - 4.0, READOUT_Y, nw + 8.0, 64.0, FIGURE, TEXT, Align::Center);
        if !p.unit.is_empty() {
            s.text(p.unit, x + nw + 8.0, READOUT_Y + 27.0, uw, 28.0, unit, TERTIARY, Align::Left);
        }
        match g.delta() {
            Some(_) => {
                // "You said 1958, 11 years off, 63 points": the distance in the round's colour.
                let pts = g.points().last().copied().unwrap_or(0);
                let parts = [(format!("You said {}, ", p.with_unit(g.value())), TERTIARY), (p.off(g.value()), scored(pts)), (format!(", {pts} points"), TERTIARY)];
                let widths: Vec<f32> = parts.iter().map(|(t, _)| LABEL.figures().width(t)).collect();
                let mut x = ((W - widths.iter().sum::<f32>()) / 2.0).round();
                for ((text, color), w) in parts.into_iter().zip(widths) {
                    s.text(text, x, READOUT_Y + 66.0, w + 2.0, 20.0, LABEL.figures(), color, Align::Left);
                    x += w;
                }
            }
            None => s.text("Drag the needle, or use the arrow keys", PAD, READOUT_Y + 66.0, INNER, 20.0, LABEL, TERTIARY, Align::Center),
        }

        // The ruler in its well.
        s.fill(PAD, WELL_Y, INNER, WELL_H, R_PANEL, Color::black(0.34));
        s.stroke(PAD, WELL_Y, INNER, WELL_H, R_PANEL, 1.0, Color::white(0.05));
        let base = RULER_Y + RULER_H - 24.0;
        s.line(PAD + 6.0, base, W - PAD - 6.0, base, 1.0, Color::white(0.22));
        let at = |v: f64| RULER_X + p.fraction(v) as f32 * RULER_W;
        for (v, weight) in p.ticks() {
            let (len, alpha) = [(6.0, 0.14), (11.0, 0.30), (20.0, 0.58)][weight as usize];
            let x = at(v).round() + 0.5;
            s.line(x, base - len, x, base, 1.0, Color::white(alpha));
            if weight == 2 {
                let label = p.format(v);
                let label = label.strip_suffix(".00").or(label.strip_suffix(".0")).unwrap_or(&label).to_string();
                s.text(label, x - 40.0, RULER_Y + RULER_H - 18.0, 80.0, 16.0, CAPTION.figures(), TERTIARY, Align::Center);
            }
        }
        let (top, bottom) = (RULER_Y + 34.0, RULER_Y + RULER_H - 18.0);
        let needle = at(g.value());
        if let Some(delta) = g.delta() {
            let truth = at(p.answer);
            let color = scored(g.points().last().copied().unwrap_or(0));
            if delta != 0.0 {
                // The bracket from the guess to the truth, and the signed distance over it.
                let (l, r, y) = (needle.min(truth), needle.max(truth), RULER_Y + 20.0);
                s.line(l, y + 8.0, l, y, 1.0, color);
                s.line(l, y, r, y, 1.0, color);
                s.line(r, y, r, y + 8.0, 1.0, color);
                let sign = if delta > 0.0 { "+" } else { "\u{2212}" };
                let label = format!("{sign}{}", p.with_unit(delta.abs()));
                s.text(label, (l + r) / 2.0 - 70.0, RULER_Y, 140.0, 16.0, Style { weight: Weight::Medium, ..CAPTION }.figures(), color, Align::Center);
            }
            s.line(truth, top, truth, bottom, 6.0, GREEN.alpha(0.18));
            s.line(truth, top, truth, bottom, 2.0, GREEN);
            s.items.push(Item::Triangle { a: (truth - 6.0, top - 8.0), b: (truth + 6.0, top - 8.0), c: (truth, top), color: GREEN });
        }
        s.line(needle, top, needle, bottom, 6.0, Color::white(0.16));
        s.line(needle, top, needle, bottom, 2.0, Color::white(1.0));
        s.glow(needle - 7.0, top - 7.0, 14.0, 14.0, 7.0, Color::white(1.0), 1.4);
        s.fill(needle - 7.0, top - 7.0, 14.0, 14.0, 7.0, ACTION);
        s.stroke(needle - 7.0, top - 7.0, 14.0, 14.0, 7.0, 1.0, Color::white(0.5));
        if self.keys && !g.locked() {
            s.ring(needle - 7.0, top - 7.0, 14.0, 14.0, 7.0);
        }
        if !g.locked() {
            s.hit(PAD, WELL_Y, INNER, WELL_H, Action::Ruler);
        }

        // Minus, the round's one button, plus.
        self.icon_button(s, PAD, CONTROLS_Y, 44.0, Icon::Minus, Action::Nudge(-1), !g.locked(), true);
        self.icon_button(s, W - PAD - 44.0, CONTROLS_Y, 44.0, Icon::Plus, Action::Nudge(1), !g.locked(), true);
        let (x, w) = (PAD + 52.0, INNER - 104.0);
        let title = if !g.locked() {
            "Lock guess".to_string()
        } else if g.finished() {
            format!("{} of {} today", g.total(), ROUNDS as u32 * 100)
        } else {
            "Next round".to_string()
        };
        if g.finished() {
            s.fill(x, CONTROLS_Y, w, 44.0, 22.0, SURFACE);
            s.text(title, x, CONTROLS_Y, w, 44.0, BODY_STRONG.figures(), TEXT.alpha(0.45), Align::Center);
        } else {
            s.fill(x, CONTROLS_Y, w, 44.0, 22.0, if self.down(Action::Lock) { ACTION.alpha(0.86) } else { ACTION });
            s.text(title, x, CONTROLS_Y, w, 44.0, BODY_STRONG, INK, Align::Center);
            s.hit(x, CONTROLS_Y, w, 44.0, Action::Lock);
        }

        self.why(s, WHY_Y, Icon::Lightbulb, None, if g.locked() { p.why } else { "" }, true);
    }

    /// A press or drag on the ruler at panel x: the needle goes there.
    pub(super) fn drag_ruler(&mut self, x: f32) -> bool {
        let Game::Dial(g) = &mut self.game else { return false };
        g.set_fraction(((x - RULER_X) / RULER_W) as f64)
    }

    pub(super) fn dial_act(&mut self, action: Action) -> bool {
        let Game::Dial(g) = &mut self.game else { return false };
        match action {
            Action::Nudge(steps) => g.nudge(steps),
            // One button: lock the guess, then go to the next round.
            Action::Lock => g.lock().is_some() || g.next_round(),
            _ => false,
        }
    }

    pub(super) fn dial_key(&mut self, key: Key, shift: bool) -> Outcome {
        let far = if shift { 10 } else { 1 };
        let action = match key {
            Key::Left | Key::Down => Action::Nudge(-far),
            Key::Right | Key::Up => Action::Nudge(far),
            Key::Char('-') => Action::Nudge(-1),
            Key::Char('+' | '=') => Action::Nudge(1),
            Key::Enter | Key::Space if self.finished() => return self.enter_proceeds(),
            Key::Enter | Key::Space => Action::Lock,
            _ => return Outcome::None,
        };
        self.play(action)
    }
}
