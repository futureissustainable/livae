//! Pulse: the level switch and the step count, the 3 × 3 grid in its well with the lit square glowing, twenty
//! progress ticks, one line of feedback, and Play with the wide Match button (Space).

use super::*;
use crate::games::pulse::{Pulse, Tick, STEPS};

pub(super) const H: f32 = 660.0;
const WELL: f32 = 316.0;
const WELL_Y: f32 = TOP + 52.0;
const CELL: f32 = 88.0;
const TICKS_Y: f32 = WELL_Y + WELL + 16.0;
const CONTROLS_Y: f32 = TICKS_Y + 64.0;

impl Session {
    pub(super) fn pulse(&self, s: &mut Scene, g: &Pulse) {
        // 2-back / 3-back: a two-part switch, the chosen part light.
        s.fill(PAD, TOP, 156.0, 32.0, 16.0, SURFACE);
        for (k, n) in [2usize, 3].into_iter().enumerate() {
            let x = PAD + 2.0 + k as f32 * 76.0;
            let on = g.n() == n;
            if on {
                s.fill(x, TOP + 2.0, 76.0, 28.0, 14.0, ACTION);
            }
            s.text(format!("{n}-back"), x, TOP + 2.0, 76.0, 28.0, BUTTON, if on { INK } else { SECONDARY }, Align::Center);
            s.hit(x, TOP + 2.0, 76.0, 28.0, Action::Level(n));
        }
        s.text(format!("{} / {STEPS}", g.step()), W - PAD - 100.0, TOP, 100.0, 32.0, LABEL.figures(), TERTIARY, Align::Right);

        // The well and its nine squares.
        let wx = (W - WELL) / 2.0;
        s.fill(wx, WELL_Y, WELL, WELL, R_PANEL, Color::black(0.34));
        s.stroke(wx, WELL_Y, WELL, WELL, R_PANEL, 1.0, Color::white(0.05));
        let lit = g.lit();
        let said = g.at().map(|i| g.ticks()[i]);
        for cell in 0..9u8 {
            let x = wx + 14.0 + (cell % 3) as f32 * (CELL + 12.0);
            let y = WELL_Y + 14.0 + (cell / 3) as f32 * (CELL + 12.0);
            if lit == Some(cell) {
                s.glow(x, y, CELL, CELL, R_MENU, ACTION, 2.2);
                s.fill(x, y, CELL, CELL, R_MENU, ACTION);
                match said {
                    Some(Tick::Hit) => s.stroke(x, y, CELL, CELL, R_MENU, 3.0, GREEN),
                    Some(Tick::FalseAlarm) => s.stroke(x, y, CELL, CELL, R_MENU, 3.0, AMBER),
                    _ => s.stroke(x, y, CELL, CELL, R_MENU, 1.0, Color::white(0.7)),
                }
            } else {
                s.fill(x, y, CELL, CELL, R_MENU, Color::white(0.045));
                s.stroke(x, y, CELL, CELL, R_MENU, 1.0, Color::white(0.05));
            }
        }

        // Twenty ticks: done ones by how they went, the one showing white.
        let x0 = (W - (STEPS as f32 * 14.0 + (STEPS - 1) as f32 * 4.0)) / 2.0;
        for (i, tick) in g.ticks().iter().enumerate() {
            let color = match tick {
                Tick::Hit => GREEN,
                Tick::Missed | Tick::FalseAlarm => AMBER,
                Tick::Passed => SECONDARY.alpha(0.55),
                Tick::Pending if g.at() == Some(i) => Color::white(1.0),
                Tick::Pending => SURFACE,
            };
            s.fill(x0 + i as f32 * 18.0, TICKS_Y, 14.0, 4.0, 2.0, color);
        }

        let (line, color) = if g.finished() {
            let caught = format!("{} of {} matches caught", g.hits(), g.matches());
            (match g.false_alarms() {
                0 => caught,
                1 => format!("{caught}, 1 false alarm"),
                f => format!("{caught}, {f} false alarms"),
            }, GREEN)
        } else {
            match g.said() {
                Some(Tick::Hit) => ("Match".to_string(), GREEN),
                Some(Tick::FalseAlarm) => ("Not a match".to_string(), AMBER),
                Some(Tick::Missed) => ("That was a match".to_string(), AMBER),
                _ if g.started() && !g.running() => ("Paused".to_string(), TERTIARY),
                _ => (format!("Same square as {} steps back? Match.", g.n()), TERTIARY),
            }
        };
        s.text(line, PAD, TICKS_Y + 20.0, INNER, 20.0, LABEL, color, Align::Center);

        let icon = if g.running() { Icon::Pause } else if g.finished() { Icon::RotateCcw } else { Icon::Play };
        self.icon_button(s, PAD, CONTROLS_Y, 44.0, icon, Action::Play, true, true);
        let (x, w) = (PAD + 52.0, INNER - 52.0);
        if g.running() {
            s.fill(x, CONTROLS_Y, w, 44.0, 22.0, if self.down(Action::Match) { ACTION.alpha(0.86) } else { ACTION });
            s.text("Match", x, CONTROLS_Y, w, 44.0, BODY_STRONG, INK, Align::Center);
            s.hit(x, CONTROLS_Y, w, 44.0, Action::Match);
        } else {
            s.fill(x, CONTROLS_Y, w, 44.0, 22.0, SURFACE);
            s.text("Match", x, CONTROLS_Y, w, 44.0, BODY_STRONG, TEXT.alpha(0.45), Align::Center);
        }
    }

    pub(super) fn pulse_act(&mut self, action: Action) -> bool {
        let Game::Pulse(g) = &mut self.game else { return false };
        match action {
            Action::Level(n) => g.set_level(n),
            Action::Play => {
                g.toggle();
                true
            }
            Action::Match => g.press().is_some(),
            _ => false,
        }
    }

    pub(super) fn pulse_key(&mut self, key: Key) -> Outcome {
        let Game::Pulse(g) = &self.game else { return Outcome::None };
        let action = match key {
            // Space is Match while the round runs, and starts (or resumes) it otherwise.
            Key::Space if g.running() => Action::Match,
            Key::Space => Action::Play,
            Key::Enter if self.finished() => return self.enter_proceeds(),
            Key::Enter if g.running() => Action::Match,
            Key::Enter | Key::Char('p' | 'P') => Action::Play,
            Key::Char('2') => Action::Level(2),
            Key::Char('3') => Action::Level(3),
            _ => return Outcome::None,
        };
        self.play(action)
    }
}
