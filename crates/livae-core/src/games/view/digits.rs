//! Digits: the target large on top with the nearest number so far, the six numbers as circles, the four
//! operations, and the trail of steps with undo and reset.

use super::*;
use crate::games::digits::{Digits, Op, Tap};

pub(super) const H: f32 = 616.0;
const TILE: f32 = 64.0;
const TILE_GAP: f32 = 14.0;
const TILES_Y: f32 = 204.0;
const OPS_Y: f32 = 288.0;
const OP_W: f32 = 64.0;
const OP_H: f32 = 40.0;
const STEPS_Y: f32 = 352.0;
const STEP_H: f32 = 28.0;

impl Session {
    pub(super) fn digits(&self, s: &mut Scene, g: &Digits) {
        s.text("TARGET", 0.0, TOP - 4.0, W, 16.0, CAPS, TERTIARY, Align::Center);
        s.text(g.target().to_string(), 0.0, TOP + 16.0, W, 64.0, FIGURE, TEXT, Align::Center);
        let (status, color) = match (&self.notice, g.solved()) {
            (Some(n), false) => (n.text.clone(), AMBER),
            (_, true) => (format!("Exact in {} step{}", g.steps().len(), if g.steps().len() == 1 { "" } else { "s" }), GREEN),
            _ => {
                let (value, away) = g.closest();
                (format!("Closest {value}, {away} away"), TERTIARY)
            }
        };
        s.text(status, 0.0, TOP + 80.0, W, 20.0, LABEL.figures(), color, Align::Center);

        // The six places: a number, a picked number (the light fill), or an empty ring once used up.
        let x0 = (W - (6.0 * TILE + 5.0 * TILE_GAP)) / 2.0;
        for (i, tile) in g.tiles().iter().enumerate() {
            let picked = g.first() == Some(i);
            let x = x0 + i as f32 * (TILE + TILE_GAP) + if picked { self.shake() } else { 0.0 };
            let action = Action::Tile(i);
            match tile {
                None => s.stroke(x, TILES_Y, TILE, TILE, TILE / 2.0, 1.0, Color::white(0.06)),
                Some(v) => {
                    let won = g.solved() && *v == g.target();
                    if won {
                        s.glow(x, TILES_Y, TILE, TILE, TILE / 2.0, GREEN, 1.6);
                    }
                    let fill = if picked && !g.solved() { ACTION } else if self.hot(action) { SURFACE_HOVER } else { SURFACE };
                    s.fill(x, TILES_Y, TILE, TILE, TILE / 2.0, fill);
                    if won {
                        s.stroke(x, TILES_Y, TILE, TILE, TILE / 2.0, 1.5, GREEN);
                    } else if !picked {
                        s.stroke(x, TILES_Y, TILE, TILE, TILE / 2.0, 1.0, Color::white(0.07));
                    }
                    let ink = if picked && !g.solved() { INK } else { TEXT };
                    s.text(v.to_string(), x, TILES_Y, TILE, TILE, Style::new(20.0, Weight::Medium, 28.0).figures(), ink, Align::Center);
                    if !g.solved() {
                        s.hit(x, TILES_Y, TILE, TILE, action);
                    }
                }
            }
            if self.keys && self.cursor == i && !g.solved() {
                s.ring(x, TILES_Y, TILE, TILE, TILE / 2.0);
            }
        }

        // The operations: outlined, the chosen one light.
        let x0 = (W - (4.0 * OP_W + 3.0 * 8.0)) / 2.0;
        for (k, op) in Op::ALL.into_iter().enumerate() {
            let x = x0 + k as f32 * (OP_W + 8.0);
            let action = Action::Op(op);
            let on = g.op() == Some(op);
            if on {
                s.fill(x, OPS_Y, OP_W, OP_H, OP_H / 2.0, ACTION);
            } else {
                if self.hot(action) {
                    s.fill(x, OPS_Y, OP_W, OP_H, OP_H / 2.0, SURFACE);
                }
                s.stroke(x, OPS_Y, OP_W, OP_H, OP_H / 2.0, 1.0, Color::rgb(dark::LINE_STRONG));
            }
            s.text(op.symbol(), x, OPS_Y, OP_W, OP_H, Style::new(20.0, Weight::Regular, 28.0), if on { INK } else { SECONDARY }, Align::Center);
            s.hit(x, OPS_Y, OP_W, OP_H, action);
        }

        // The trail.
        s.text("Steps", PAD, STEPS_Y, 200.0, 32.0, ROW, SECONDARY, Align::Left);
        let any = !g.steps().is_empty();
        self.icon_button(s, W - PAD + 6.0 - 32.0, STEPS_Y, 32.0, Icon::RotateCcw, Action::Reset, any, false);
        self.icon_button(s, W - PAD + 6.0 - 68.0, STEPS_Y, 32.0, Icon::Undo2, Action::Undo, any, false);
        s.items.push(Item::Hairline { x: 0.0, y: STEPS_Y + 36.0, w: W });
        let y0 = STEPS_Y + 40.0;
        if !any {
            s.text("Pick a number, an operation, then another number.", PAD, y0, INNER, STEP_H, BODY, TERTIARY, Align::Left);
        }
        for (n, step) in g.steps().iter().enumerate() {
            let y = y0 + n as f32 * STEP_H;
            s.text((n + 1).to_string(), PAD, y, 16.0, STEP_H, CAPTION.figures(), TERTIARY, Align::Left);
            let left = format!("{} {} {} = ", step.a, step.op.symbol(), step.b);
            let left_w = BODY.figures().width(&left);
            s.text(left, PAD + 28.0, y, left_w + 2.0, STEP_H, BODY.figures(), SECONDARY, Align::Left);
            s.text(step.result.to_string(), PAD + 28.0 + left_w, y, 120.0, STEP_H, BODY_STRONG.figures(), TEXT, Align::Left);
        }
    }

    pub(super) fn digits_act(&mut self, action: Action) -> bool {
        let Game::Digits(g) = &mut self.game else { return false };
        match action {
            Action::Tile(i) => {
                let tap = g.tap(i);
                if tap != Tap::Ignored {
                    self.cursor = i;
                }
                if tap == Tap::Invalid {
                    self.shake_ms = SHAKE_MS;
                    self.say("That needs a whole number above zero");
                }
                tap != Tap::Ignored
            }
            Action::Op(op) => g.choose(op),
            Action::Undo => g.undo(),
            Action::Reset => {
                let any = !g.steps().is_empty();
                g.reset();
                any
            }
            _ => false,
        }
    }

    pub(super) fn digits_key(&mut self, key: Key) -> Outcome {
        let Game::Digits(g) = &self.game else { return Outcome::None };
        let live: Vec<usize> = (0..6).filter(|i| g.tiles()[*i].is_some()).collect();
        // The cursor walks over the numbers still on the table.
        let cursor = self.cursor;
        let step = |by: isize| -> usize {
            let at = live.iter().position(|i| *i == cursor).unwrap_or(0) as isize;
            live.get((at + by).rem_euclid(live.len().max(1) as isize) as usize).copied().unwrap_or(0)
        };
        let action = match key {
            Key::Char(c @ '1'..='6') => Action::Tile(c as usize - '1' as usize),
            Key::Char('+') => Action::Op(Op::Add),
            Key::Char('-') => Action::Op(Op::Sub),
            Key::Char('*' | 'x' | 'X') => Action::Op(Op::Mul),
            Key::Char('/') => Action::Op(Op::Div),
            Key::Char('z' | 'Z' | 'u' | 'U') | Key::Backspace => Action::Undo,
            Key::Char('r' | 'R') => Action::Reset,
            Key::Left | Key::Up => {
                self.cursor = step(-1);
                return Outcome::Redraw;
            }
            Key::Right | Key::Down => {
                self.cursor = step(1);
                return Outcome::Redraw;
            }
            Key::Space => Action::Tile(cursor),
            Key::Enter if self.finished() => return self.enter_proceeds(),
            Key::Enter => Action::Tile(cursor),
            _ => return Outcome::None,
        };
        self.play(action)
    }
}
