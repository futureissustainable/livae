//! The frame around a drill: the time draining under the header, the three rounds and the points, then the drill
//! itself, and once answered the reason under a fading hairline. Every drill has the same height, so a Daily Sharp
//! goes from round to round without the panel moving.

use super::*;
use crate::games::sharp::{Answer, Drill, SURE};

pub(super) const H: f32 = 700.0;
const DRAIN_Y: f32 = 70.0;
/// The question, and what is under it.
pub(super) const Q_Y: f32 = 118.0;
pub(super) const BODY_Y: f32 = 158.0;
pub(super) const BODY_H: f32 = 294.0;
/// The row that locks the answer: three confidences, or four reasons.
pub(super) const ROW_Y: f32 = 466.0;
pub(super) const WHY_Y: f32 = 540.0;
const SURE_W: f32 = 162.0;
const SURE_H: f32 = 56.0;

/// "+60", "−50", "0".
pub(super) fn signed(points: i32) -> String {
    match points {
        0 => "0".into(),
        p if p < 0 => format!("\u{2212}{}", -p),
        p => format!("+{p}"),
    }
}

impl Session {
    pub(super) fn run(&self, s: &mut Scene, run: &Run) {
        let (seconds, share) = run.left();
        let low = !run.answered() && seconds <= 10;
        s.fill(0.0, DRAIN_Y, W, 2.0, 0.0, Color::white(0.06));
        // The time left, brighter towards its end, in whole points so the pieces meet.
        let end = (W * share).round();
        for k in 0..40 {
            let (from, to) = ((end * k as f32 / 40.0).round(), (end * (k + 1) as f32 / 40.0).round());
            let a = if run.answered() { 0.2 } else { 0.2 + 0.8 * (k + 1) as f32 / 40.0 };
            s.fill(from, DRAIN_Y, to - from, 2.0, 0.0, if low { AMBER.alpha(a) } else { Color::white(a) });
        }

        let colors: Vec<Color> = run.done().iter().map(|a| if a.ok { GREEN } else { AMBER }).collect();
        self.pips(s, 84.0, crate::games::sharp::ROUNDS, run.at(), &colors);
        let (total, word) = (signed(run.total()), " points");
        let ww = LABEL.width(word).ceil();
        s.text(word, W - PAD - ww, 84.0, ww + 1.0, 20.0, LABEL, TERTIARY, Align::Right);
        s.text(total, W - PAD - ww - 80.0, 84.0, 80.0, 20.0, Style { weight: Weight::Medium, ..LABEL }.figures(), TEXT, Align::Right);

        match &run.drill {
            Drill::Flaw(g) => self.flaw(s, g),
            Drill::Dial(g) => self.dial(s, g),
            Drill::Verdict(g) => self.verdict(s, g),
            Drill::Digits(g) => self.digits(s, g),
        }
    }

    /// What the answer was and why, under a hairline: a strong line, then `text` (three lines without the strong one).
    pub(super) fn reveal(&self, s: &mut Scene, strong: &str, text: &str) {
        s.items.push(Item::Hairline { x: 0.0, y: WHY_Y, w: W });
        s.icon(Icon::Lightbulb, PAD, WHY_Y + 18.0, 16.0, YELLOW);
        let (x, w) = (PAD + 28.0, INNER - 28.0);
        if strong.is_empty() {
            s.paragraph(text, x, WHY_Y + 16.0, w, 66.0, BODY, SECONDARY, Align::Left);
        } else {
            s.text(strong, x, WHY_Y + 16.0, w, 22.0, BODY_STRONG, TEXT, Align::Left);
            s.paragraph(text, x, WHY_Y + 38.0, w, 44.0, BODY, SECONDARY, Align::Left);
        }
    }

    /// The three confidences, each with what it wins or costs; once answered, the staked one with its points.
    pub(super) fn confidences(&self, s: &mut Scene, ready: bool, answer: Option<Answer>, stakes: impl Fn(usize) -> (i32, i32)) {
        for (i, sure) in SURE.into_iter().enumerate() {
            let x = PAD + i as f32 * (SURE_W + 9.0);
            let action = Action::Sure(i);
            let staked = answer.filter(|a| a.sure == Some(sure));
            let dim = if staked.is_some() || (ready && answer.is_none()) { 1.0 } else { 0.4 };
            let color = if answer.is_some_and(|a| a.ok) { GREEN } else { AMBER };
            s.fill(x, ROW_Y, SURE_W, SURE_H, R_MENU, if staked.is_some() || (ready && self.hot(action)) { SURFACE_STRONG } else { SURFACE });
            s.stroke(x, ROW_Y, SURE_W, SURE_H, R_MENU, if staked.is_some() { 1.5 } else { 1.0 }, if staked.is_some() { color } else { Color::white(0.08 * dim) });
            s.text(format!("{sure}% sure"), x, ROW_Y + 8.0, SURE_W, 22.0, BODY_STRONG, TEXT.alpha(dim), Align::Center);
            let (text, ink) = match staked {
                Some(a) => (format!("{} points", signed(a.points)), color),
                None => {
                    let (win, loss) = stakes(i);
                    (format!("{} or {}", signed(win), signed(loss)), SECONDARY.alpha(dim))
                }
            };
            s.text(text, x, ROW_Y + 30.0, SURE_W, 18.0, SMALL.figures(), ink, Align::Center);
            if ready && answer.is_none() {
                if self.keys && self.sure == i {
                    s.ring(x, ROW_Y, SURE_W, SURE_H, R_MENU);
                }
                s.hit(x, ROW_Y, SURE_W, SURE_H, action);
            }
        }
    }

    pub(super) fn run_act(&mut self, action: Action) -> bool {
        let Game::Run(run) = &mut self.game else { return false };
        match (&mut run.drill, action) {
            (Drill::Flaw(g), Action::Part(i)) => {
                self.cursor = i;
                g.pick(i)
            }
            (Drill::Flaw(g), Action::Sure(i)) => g.stake(i),
            (Drill::Dial(g), Action::Sure(i)) => g.stake(i),
            (Drill::Verdict(g), Action::Side(i)) => g.pick(i),
            (Drill::Verdict(g), Action::Reason(r)) => g.say(r),
            (Drill::Digits(g), Action::Pad(c)) => g.press(c),
            (Drill::Digits(g), Action::Erase) => g.erase(),
            (Drill::Digits(g), Action::Submit) => g.submit(),
            _ => false,
        }
    }

    pub(super) fn run_key(&mut self, key: Key, shift: bool) -> Outcome {
        let Game::Run(run) = &self.game else { return Outcome::None };
        if run.answered() {
            return if matches!(key, Key::Enter | Key::Space) { self.enter_proceeds() } else { Outcome::None };
        }
        let action = match &run.drill {
            Drill::Flaw(_) => self.flaw_key(key),
            Drill::Dial(_) => self.dial_key(key, shift),
            Drill::Verdict(_) => self.verdict_key(key),
            Drill::Digits(_) => match key {
                Key::Char(c) => Some(Action::Pad(c)),
                Key::Backspace => Some(Action::Erase),
                Key::Enter => Some(Action::Submit),
                _ => None,
            },
        };
        action.map_or(Outcome::Redraw, |a| self.play(a))
    }

    /// The keyboard's confidence, one to the side.
    pub(super) fn step_sure(&mut self, right: bool) {
        self.sure = if right { (self.sure + 1).min(SURE.len() - 1) } else { self.sure.saturating_sub(1) };
    }
}
