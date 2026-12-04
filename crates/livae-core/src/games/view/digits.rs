//! Digits: what the other side says with its figures on the left, over the answer being typed; the pad on the right.

use super::run::{Q_Y, WHY_Y};
use super::*;
use crate::games::digits::{Digits, TOLERANCE};

const LEFT_W: f32 = 252.0;
const KEY_W: f32 = 70.0;
const KEY_H: f32 = 76.0;
const GAP: f32 = 9.0;
const PAD_X: f32 = PAD + INNER - 3.0 * KEY_W - 2.0 * GAP;
const SAY_H: f32 = 56.0;
const SAY_Y: f32 = Q_Y + 4.0 * (KEY_H + GAP);
const BOX_H: f32 = 76.0;
const BOX_Y: f32 = SAY_Y + SAY_H - BOX_H;

impl Session {
    pub(super) fn digits(&self, s: &mut Scene, g: &Digits) {
        let sum = g.sum();
        let answer = g.answer();
        s.paragraph(sum.say, PAD, Q_Y, LEFT_W, 112.0, TITLE, TEXT, Align::Left);
        let top = Q_Y + metrics::lines(sum.say, LEFT_W, TITLE.size, TITLE.weight) as f32 * TITLE.line + 18.0;
        for (i, (name, figure)) in sum.facts.iter().enumerate() {
            let y = top + i as f32 * 38.0;
            if i > 0 {
                s.line(PAD, y, PAD + LEFT_W, y, 1.0, LINE);
            }
            s.text(*name, PAD, y, LEFT_W, 38.0, BODY, SECONDARY, Align::Left);
            s.text(figure.clone(), PAD, y, LEFT_W, 38.0, BODY_STRONG.figures(), TEXT, Align::Right);
        }

        // The answer, in a field: its lower edge is the strong one, or the colour of how it went.
        let edge = match answer {
            None => Color::rgb([0x7c, 0x7c, 0x7c]),
            Some(a) if a.ok => GREEN,
            Some(_) => AMBER,
        };
        s.fill(PAD, BOX_Y, LEFT_W, BOX_H, R_PANEL, Color::black(0.40));
        s.stroke(PAD, BOX_Y, LEFT_W, BOX_H, R_PANEL, if answer.is_some() { 1.5 } else { 1.0 }, if answer.is_some() { edge } else { LINE_STRONG });
        if answer.is_none() {
            s.line(PAD + 14.0, BOX_Y + BOX_H - 1.0, PAD + LEFT_W - 14.0, BOX_Y + BOX_H - 1.0, 1.0, edge);
        }
        let big = Style { size: 30.0, ..FIGURE };
        let typed_w = big.width(g.typed()).ceil();
        s.text(g.typed(), PAD + 16.0, BOX_Y, typed_w + 1.0, BOX_H, big, TEXT, Align::Left);
        let unit_w = LABEL.width(sum.unit).ceil() + 1.0;
        let right = if answer.is_none() { PAD + LEFT_W - 46.0 } else { PAD + LEFT_W - 16.0 };
        s.text(sum.unit, right - unit_w, BOX_Y, unit_w, BOX_H, LABEL, TERTIARY, Align::Left);
        if answer.is_none() {
            s.fill(PAD + 18.0 + typed_w, BOX_Y + 21.0, 2.0, BOX_H - 42.0, 1.0, Color::white(1.0));
            self.icon_button(s, PAD + LEFT_W - 42.0, BOX_Y + (BOX_H - 32.0) / 2.0, 32.0, Icon::Delete, Action::Erase, !g.typed().is_empty(), false);
        }

        let fade = if answer.is_some() { 0.35 } else { 1.0 };
        for (i, c) in "123456789.0k".chars().enumerate() {
            let (x, y) = (PAD_X + (i % 3) as f32 * (KEY_W + GAP), Q_Y + (i / 3) as f32 * (KEY_H + GAP));
            let action = Action::Pad(c);
            s.fill(x, y, KEY_W, KEY_H, R_MENU, if self.down(action) { SURFACE_STRONG } else if answer.is_none() && self.hot(action) { SURFACE_HOVER } else { SURFACE });
            s.stroke(x, y, KEY_W, KEY_H, R_MENU, 1.0, Color::white(0.06));
            s.text(c.to_string(), x, y, KEY_W, KEY_H, Style::new(22.0, Weight::Medium, 28.0).figures(), TEXT.alpha(fade), Align::Center);
            if answer.is_none() {
                s.hit(x, y, KEY_W, KEY_H, action);
            }
        }
        self.primary_button(s, PAD_X, SAY_Y, 3.0 * KEY_W + 2.0 * GAP, SAY_H, "Say it", Action::Submit, answer.is_none() && !g.typed().is_empty());

        let Some(a) = answer else {
            s.text(format!("Within {}% counts. Nobody on a call needs the cents.", TOLERANCE * 100.0), PAD, SAY_Y + SAY_H + 14.0, INNER, 20.0, LABEL, TERTIARY, Align::Left);
            return;
        };
        let exact = g.exact();
        let how = match g.missed_by() {
            None => format!("Out of time. It is {exact}."),
            Some(off) if off < 0.05 => format!("Spot on: {exact}."),
            Some(off) if a.ok => format!("It is {exact}. You were {off:.1}% off: close enough."),
            Some(off) if off < 90.0 => format!("It is {exact}. You were {off:.0}% off."),
            Some(_) => format!("It is {exact}. Check the zeros."),
        };
        self.reveal(s, &how, "");
        for (i, step) in sum.steps.iter().enumerate() {
            s.text(step.clone(), PAD + 28.0, WHY_Y + 38.0 + i as f32 * 22.0, INNER - 28.0, 22.0, BODY.figures(), SECONDARY, Align::Left);
        }
    }
}
