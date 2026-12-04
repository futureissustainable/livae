//! Dial: the question, the range large, and a ruler with two handles. Staking a confidence drops the truth on the
//! ruler: green when it lies inside the range.

use super::run::{Q_Y, ROW_Y};
use super::*;
use crate::games::dial::Dial;
use crate::games::sharp::Drill;

const READOUT_Y: f32 = 186.0;
const WELL_Y: f32 = 282.0;
const WELL_H: f32 = ROW_Y - 14.0 - WELL_Y;
const RULER_X: f32 = PAD + 24.0;
const RULER_W: f32 = INNER - 48.0;
const BASE: f32 = WELL_Y + 126.0;
const KNOB_Y: f32 = WELL_Y + 60.0;
const KNOB: f32 = 22.0;

impl Session {
    pub(super) fn dial(&self, s: &mut Scene, g: &Dial) {
        let p = g.prompt();
        let answer = g.answer();
        s.paragraph(p.q, PAD, Q_Y, INNER, 56.0, TITLE, TEXT, Align::Left);

        // The range, as large as fits: "900 to 1,800 kWh".
        let [lo, hi] = g.range();
        let (from, to) = (p.format(lo), p.format(hi));
        let small = Style::new(20.0, Weight::Regular, 28.0);
        let unit_w = if p.unit.is_empty() { 0.0 } else { small.width(p.unit).ceil() + 10.0 };
        let to_w = small.width("to").ceil() + 28.0;
        let (big, fw, tw) = [44.0, 36.0, 28.0].into_iter().map(|size| Style { size, ..FIGURE }).map(|b| (b, b.width(&from).ceil(), b.width(&to).ceil())).find(|(_, f, t)| f + t + to_w + unit_w <= INNER).unwrap_or((Style { size: 24.0, ..FIGURE }, 180.0, 180.0));
        let mut x = ((W - fw - to_w - tw - unit_w) / 2.0).round();
        s.text(from, x, READOUT_Y, fw + 1.0, 56.0, big, TEXT, Align::Left);
        x += fw;
        s.text("to", x, READOUT_Y + 10.0, to_w, 40.0, small, TERTIARY, Align::Center);
        x += to_w;
        s.text(to, x, READOUT_Y, tw + 1.0, 56.0, big, TEXT, Align::Left);
        s.text(p.unit, x + tw + 10.0, READOUT_Y + 10.0, unit_w, 40.0, small, TERTIARY, Align::Left);
        let (line, color) = match answer {
            None => ("A narrower range pays more".to_string(), TERTIARY),
            Some(a) if a.sure.is_none() => (format!("Out of time. It is {}.", p.with_unit(p.answer)), AMBER),
            Some(a) if a.ok => (format!("Inside: it is {}.", p.with_unit(p.answer)), GREEN),
            Some(_) => (format!("{} your range: it is {}.", if p.answer < lo { "Below" } else { "Above" }, p.with_unit(p.answer)), AMBER),
        };
        s.text(line, PAD, READOUT_Y + 60.0, INNER, 20.0, LABEL.figures(), color, Align::Center);

        // The ruler in its well.
        s.fill(PAD, WELL_Y, INNER, WELL_H, R_PANEL, Color::black(0.40));
        s.stroke(PAD, WELL_Y, INNER, WELL_H, R_PANEL, 1.0, Color::white(0.06));
        let at = |v: f64| RULER_X + p.fraction(v) as f32 * RULER_W;
        s.line(PAD + 8.0, BASE, W - PAD - 8.0, BASE, 1.0, Color::white(0.22));
        for (v, weight) in p.ticks() {
            let (len, alpha) = [(6.0, 0.14), (11.0, 0.30), (20.0, 0.58)][weight as usize];
            let x = at(v).round() + 0.5;
            s.line(x, BASE - len, x, BASE, 1.0, Color::white(alpha));
            if weight == 2 {
                s.text(p.tick(v), x - 30.0, BASE + 8.0, 60.0, 18.0, SMALL.figures(), SECONDARY, Align::Center);
            }
        }
        let (a, b) = (at(lo), at(hi));
        let color = match answer {
            None => Color::white(1.0),
            Some(r) if r.ok => GREEN,
            Some(_) => AMBER,
        };
        s.fill(a, KNOB_Y, b - a, BASE - KNOB_Y, 0.0, color.alpha(0.13));
        for (i, x) in [a, b].into_iter().enumerate() {
            let held = answer.is_none() && g.hand() == i && (self.dragging || self.keys);
            s.line(x, KNOB_Y, x, BASE + 4.0, 2.0, color);
            s.glow(x - KNOB / 2.0, KNOB_Y - KNOB / 2.0, KNOB, KNOB, KNOB / 2.0, color, if held { 1.6 } else { 0.8 });
            s.fill(x - KNOB / 2.0, KNOB_Y - KNOB / 2.0, KNOB, KNOB, KNOB / 2.0, if answer.is_some() { color } else { ACTION });
            if held && self.keys {
                s.ring(x - KNOB / 2.0, KNOB_Y - KNOB / 2.0, KNOB, KNOB, KNOB / 2.0);
            }
        }
        if answer.is_some() {
            // The truth: a marker over the range, its value beside it.
            let x = at(p.answer);
            let y = WELL_Y + 22.0;
            s.line(x, y + 16.0, x, BASE, 2.0, Color::white(1.0));
            s.items.push(Item::Triangle { a: (x - 6.0, y + 12.0), b: (x + 6.0, y + 12.0), c: (x, y + 20.0), color: Color::white(1.0) });
            let label = p.format(p.answer);
            let w = BODY_STRONG.figures().width(&label).ceil() + 4.0;
            s.text(label, (x - w / 2.0).clamp(PAD + 8.0, W - PAD - 8.0 - w), y - 14.0, w, 22.0, BODY_STRONG.figures(), Color::white(1.0), Align::Center);
            self.reveal(s, p.how, p.why);
        } else {
            s.hit(PAD, WELL_Y, INNER, WELL_H, Action::Ruler);
        }
        self.confidences(s, true, answer, |l| g.stakes(l));
    }

    /// A press on the ruler at panel x takes the nearer handle there.
    pub(super) fn grab_ruler(&mut self, x: f32) {
        if let Game::Run(run) = &mut self.game
            && let Drill::Dial(g) = &mut run.drill
        {
            g.grab(((x - RULER_X) / RULER_W) as f64);
            // Holding a handle does not move it; a press beside it brings it over.
            if (x - RULER_X - g.prompt().fraction(g.range()[g.hand()]) as f32 * RULER_W).abs() > KNOB {
                self.drag_ruler(x);
            }
        }
    }

    pub(super) fn drag_ruler(&mut self, x: f32) -> bool {
        let Game::Run(run) = &mut self.game else { return false };
        let Drill::Dial(g) = &mut run.drill else { return false };
        g.drag(((x - RULER_X) / RULER_W) as f64)
    }

    /// Left and right move the held handle (ten steps with Shift), Space changes hands, up and down choose the
    /// confidence, Enter stakes it.
    pub(super) fn dial_key(&mut self, key: Key, shift: bool) -> Option<Action> {
        let sure = self.sure;
        let Game::Run(run) = &mut self.game else { return None };
        let Drill::Dial(g) = &mut run.drill else { return None };
        match key {
            Key::Left | Key::Right => {
                let by = if shift { 10 } else { 1 };
                g.nudge(if key == Key::Left { -by } else { by });
                None
            }
            Key::Space => {
                g.swap_hand();
                None
            }
            Key::Up | Key::Down => {
                self.step_sure(key == Key::Up);
                None
            }
            Key::Enter => Some(Action::Sure(sure)),
            _ => None,
        }
    }
}
