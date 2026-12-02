//! Chrono: five cards on a numbered rail, earliest on top. Drag a card to its place, press two cards to swap them,
//! or pick one and move it with its arrows; whichever way, the cards that change rows glide there. Locking shows
//! each year in green, amber or red, a thread along the rail in the true order, and under the hairline why the
//! chosen milestone matters.

use super::*;
use crate::games::timeline::{year_label, Chrono, Place, CARDS};

pub(super) const H: f32 = 664.0;
const CARD_H: f32 = 56.0;
const PITCH: f32 = 64.0;
const CARD_X: f32 = PAD + 40.0;
const CARD_W: f32 = INNER - 40.0;
const RAIL_X: f32 = PAD + 12.5;
const BAR_Y: f32 = TOP + CARD_H + 4.0 * PITCH + 20.0;
const WHY_Y: f32 = BAR_Y + 40.0 + 20.0;
/// A held card must travel this far before the press becomes a drag.
const DRAG_SLOP: f32 = 4.0;
/// A card's way to its row shrinks to 1/e in this time: about a fifth of a second until it rests.
const GLIDE_MS: f32 = 50.0;
/// A carried card is opaque (it passes over the others) with a soft shadow under it.
const CARRIED_FILL: Color = Color::rgb(dark::SURFACE_STRONG);

/// The card the pointer went down on, before the lock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Held {
    /// The row the card belongs to now; it changes as the card is carried past the others.
    row: usize,
    /// From the card's top down to where it was taken hold of.
    grip: f32,
    /// The pointer's height when it went down, and now.
    down: f32,
    y: f32,
    /// Carried far enough to be a drag, not a press.
    lifted: bool,
}

impl Held {
    /// The top of the carried card: with the pointer, never off the rail.
    fn top(&self) -> f32 {
        (self.y - self.grip).clamp(row_top(0), row_top(CARDS - 1))
    }
}

fn row_top(row: usize) -> f32 {
    TOP + row as f32 * PITCH
}

/// The order went from `before` to `after`: every card that changed rows starts where it was shown and glides.
fn glide_from(glide: &mut [f32; CARDS], before: [usize; CARDS], after: [usize; CARDS]) {
    for (old, card) in before.into_iter().enumerate() {
        if let Some(new) = after.iter().position(|c| *c == card) {
            glide[card] += (old as f32 - new as f32) * PITCH;
        }
    }
}

/// A place's colour, its quiet fill and its word.
fn placed(p: Place) -> (Color, Color, &'static str) {
    match p {
        Place::Exact => (GREEN, GREEN_FILL, "exact"),
        Place::Close => (AMBER, AMBER_FILL, "close"),
        Place::Off => (RED, RED_FILL, "off"),
    }
}

impl Session {
    pub(super) fn chrono(&self, s: &mut Scene, g: &Chrono) {
        let rows = g.rows();
        let mid = |row: usize| TOP + row as f32 * PITCH + CARD_H / 2.0;
        s.line(RAIL_X, TOP + 12.0, RAIL_X, TOP + CARD_H + 4.0 * PITCH - 12.0, 1.0, Color::white(0.16));

        // Once locked: a thread through the cards in their true order. Neighbours join straight down the rail; a
        // jump bows out to the left, further the longer it is.
        if g.locked() {
            let thread = TEXT.alpha(0.62);
            let at = |card: usize| rows.iter().position(|c| *c == card).unwrap_or(0);
            for pair in g.sorted().windows(2) {
                let (a, b) = (at(pair[0]), at(pair[1]));
                if b == a + 1 {
                    s.line(RAIL_X, mid(a), RAIL_X, mid(b), 1.5, thread);
                } else {
                    let bow = (RAIL_X - 16.0 - 9.0 * a.abs_diff(b) as f32).max(RAIL_X - 44.0);
                    s.items.push(Item::Curve { from: (RAIL_X, mid(a)), c1: (bow, mid(a)), c2: (bow, mid(b)), to: (RAIL_X, mid(b)), width: 1.5, color: thread });
                }
            }
        }

        let carried = self.held.filter(|h| h.lifted);
        for (row, &card) in rows.iter().enumerate() {
            let place = g.locked().then(|| placed(g.place(card)));
            // The rail's numbered stop.
            let (node_fill, node_edge, node_ink) = match place {
                Some((color, fill, _)) => (fill, color.alpha(0.45), color),
                None => (Color::rgb([0x0b, 0x0b, 0x0c]), LINE_STRONG, TERTIARY),
            };
            s.fill(PAD + 1.0, mid(row) - 11.5, 23.0, 23.0, 11.5, node_fill);
            s.stroke(PAD + 1.0, mid(row) - 11.5, 23.0, 23.0, 11.5, 1.0, node_edge);
            s.text((row + 1).to_string(), PAD + 1.0, mid(row) - 11.5, 23.0, 23.0, Style { weight: Weight::Medium, ..CAPTION }, node_ink, Align::Center);
            // A row is pressed where it rests, wherever its card is on the way there.
            s.hit(CARD_X, row_top(row), CARD_W, CARD_H, Action::Card(row));
            if carried.is_some_and(|h| h.row == row) {
                // The carried card's own row waits for it, empty.
                s.stroke(CARD_X, row_top(row), CARD_W, CARD_H, R_MENU, 1.0, Color::white(0.10));
            } else {
                self.card(s, g, row, card, self.glide[card], false);
            }
        }
        // The carried card last, over the others, where the pointer holds it.
        if let Some(h) = carried {
            self.card(s, g, h.row, rows[h.row], h.top() - row_top(h.row), true);
        }

        // Under the cards: the tally once locked, and the one button.
        if g.locked() {
            let (exact, close, off) = g.tally();
            let mut x = PAD;
            for (n, p) in [(exact, Place::Exact), (close, Place::Close), (off, Place::Off)] {
                if n == 0 && p == Place::Off {
                    continue;
                }
                let (color, _, word) = placed(p);
                s.fill(x, BAR_Y + 16.0, 8.0, 8.0, 4.0, color);
                let count = n.to_string();
                let strong = Style { weight: Weight::Medium, ..LABEL }.figures();
                s.text(count.clone(), x + 14.0, BAR_Y, 20.0, 40.0, strong, TEXT, Align::Left);
                let wx = x + 14.0 + strong.width(&count) + 5.0;
                s.text(word, wx, BAR_Y, 60.0, 40.0, LABEL, TERTIARY, Align::Left);
                x = wx + LABEL.width(word) + 14.0;
            }
            let title = if g.showing_truth() { "My order" } else { "True order" };
            let w = self.button_width("True order");
            self.quiet_button(s, W - PAD - w, BAR_Y, w, 40.0, title, Action::Truth, true);
        } else {
            s.text("Earliest on top", PAD, BAR_Y, 200.0, 40.0, LABEL, TERTIARY, Align::Left);
            let w = self.button_width("Lock order");
            self.primary_button(s, W - PAD - w, BAR_Y, w, 40.0, "Lock order", Action::Lock, true);
        }

        match g.why() {
            Some(card) => {
                let e = g.event(card);
                self.why(s, WHY_Y, Icon::Lightbulb, Some(&format!("{}, {}", e.title, year_label(e.year))), e.why, true);
            }
            None => self.why(s, WHY_Y, Icon::Hand, None, "Drag a card to its place, press two cards to swap them, or pick one and move it with its arrows.", false),
        }
    }

    /// The card of `row`, drawn `off` points below where the row rests: gliding there, or `carried` by the pointer.
    fn card(&self, s: &mut Scene, g: &Chrono, row: usize, card: usize, off: f32, carried: bool) {
        let e = g.event(card);
        let y = row_top(row) + off;
        let place = g.locked().then(|| placed(g.place(card)));
        let action = Action::Card(row);
        let picked = g.picked() == Some(row);
        let chosen = g.why() == Some(card);
        let (fill, edge) = if carried {
            (CARRIED_FILL, Color::white(0.30))
        } else if picked {
            (SURFACE_STRONG, Color::white(0.30))
        } else if chosen {
            (SURFACE_HOVER, Color::white(0.22))
        } else if self.hot(action) {
            (SURFACE_HOVER, Color::white(0.05))
        } else {
            (SURFACE, Color::white(0.05))
        };
        if carried {
            s.glow(CARD_X, y + 2.0, CARD_W, CARD_H, R_MENU, Color::black(1.0), 2.4);
        }
        s.fill(CARD_X, y, CARD_W, CARD_H, R_MENU, fill);
        s.stroke(CARD_X, y, CARD_W, CARD_H, R_MENU, 1.0, edge);
        s.icon(e.topic.icon(), CARD_X + 14.0, y + 19.0, 18.0, if picked || chosen || carried { Color::white(1.0) } else { TERTIARY });
        let text_w = CARD_W - 44.0 - 84.0;
        s.text(e.title, CARD_X + 44.0, y + 9.0, text_w, 20.0, BODY_STRONG, TEXT, Align::Left);
        s.text(e.place, CARD_X + 44.0, y + 29.0, text_w, 18.0, LABEL, TERTIARY, Align::Left);
        if let Some((color, _, _)) = place {
            s.text(year_label(e.year), CARD_X + CARD_W - 16.0 - 90.0, y, 90.0, CARD_H, Style::new(17.0, Weight::Medium, 24.0).figures(), color, Align::Right);
        } else if picked {
            // The picked card's own arrows: drawn with the card, pressed where the row rests.
            let x = CARD_X + CARD_W - 6.0 - 66.0;
            let hits = s.hits.len();
            self.icon_button(s, x, y + 12.0, 32.0, Icon::ChevronUp, Action::Shift(-1), row > 0, false);
            self.icon_button(s, x + 34.0, y + 12.0, 32.0, Icon::ChevronDown, Action::Shift(1), row + 1 < CARDS, false);
            for hit in &mut s.hits[hits..] {
                hit.y -= off;
            }
        }
        if self.keys && self.cursor == row {
            s.ring(CARD_X, y, CARD_W, CARD_H, R_MENU);
        }
    }

    /// The pointer went down on the card of `row`: it may be the start of a drag.
    pub(super) fn take_card(&mut self, row: usize, y: f32) {
        let Game::Chrono(g) = &self.game else { return };
        if !g.locked() && row < CARDS {
            self.held = Some(Held { row, grip: y - row_top(row), down: y, y, lifted: false });
        }
    }

    /// The pointer moved to height `y` with a card held: past the slop the card follows it, and each row it passes
    /// closes up behind it. True when there is something new to draw.
    pub(super) fn carry_card(&mut self, y: f32) -> bool {
        let (Some(mut h), Game::Chrono(g)) = (self.held, &mut self.game) else { return false };
        if !h.lifted {
            if (y - h.down).abs() < DRAG_SLOP {
                return false;
            }
            // A drag now, not a press: whatever was picked for a swap is let go.
            h.lifted = true;
            g.pick(None);
            self.hover = None;
        }
        h.y = y;
        let to = ((h.top() - row_top(0)) / PITCH).round() as usize;
        if to != h.row {
            let before = g.rows();
            g.move_to(h.row, to);
            h.row = to;
            glide_from(&mut self.glide, before, g.rows());
        }
        // The carried card is where the pointer is, not on its way anywhere.
        self.glide[g.rows()[h.row]] = 0.0;
        self.held = Some(h);
        true
    }

    /// The pointer came up. True when it let go of a carried card, which glides into its row; a card that was
    /// only pressed is left to the press.
    pub(super) fn drop_card(&mut self) -> bool {
        let Some(h) = self.held.take().filter(|h| h.lifted) else { return false };
        if let Game::Chrono(g) = &self.game {
            self.glide[g.rows()[h.row]] = h.top() - row_top(h.row);
        }
        self.cursor = h.row;
        true
    }

    /// `ms` of gliding. True while a card is still on its way.
    pub(super) fn settle(&mut self, ms: u32) -> bool {
        if !self.animating() {
            return false;
        }
        let keep = (-(ms as f32) / GLIDE_MS).exp();
        for g in &mut self.glide {
            *g *= keep;
            if g.abs() < 0.5 {
                *g = 0.0;
            }
        }
        true
    }

    pub(super) fn chrono_act(&mut self, action: Action) -> bool {
        let Game::Chrono(g) = &mut self.game else { return false };
        match action {
            Action::Card(row) => {
                let before = g.rows();
                let ok = g.tap(row);
                if ok {
                    self.cursor = row;
                }
                glide_from(&mut self.glide, before, g.rows());
                ok
            }
            Action::Shift(by) => {
                let Some(row) = g.picked() else { return false };
                let before = g.rows();
                let ok = g.shift(row, by);
                if let Some(now) = g.picked() {
                    self.cursor = now;
                }
                glide_from(&mut self.glide, before, g.rows());
                ok
            }
            Action::Lock => {
                let ok = g.lock();
                self.cursor = 0;
                ok
            }
            Action::Truth => g.toggle_truth(),
            _ => false,
        }
    }

    pub(super) fn chrono_key(&mut self, key: Key) -> Outcome {
        let Game::Chrono(g) = &mut self.game else { return Outcome::None };
        let by: isize = match key {
            Key::Up => -1,
            Key::Down => 1,
            Key::Enter if g.locked() => return self.enter_proceeds(),
            Key::Enter => return self.play(Action::Lock),
            Key::Char('t' | 'T') => return self.play(Action::Truth),
            // Space picks the card under the cursor up, or puts it down.
            Key::Space if !g.locked() => {
                let row = self.cursor;
                g.pick(if g.picked() == Some(row) { None } else { Some(row) });
                return Outcome::Redraw;
            }
            _ => return Outcome::None,
        };
        // A picked card travels with the arrows; otherwise only the cursor moves. Once locked, the cursor's card
        // shows its reason.
        if g.picked().is_some() {
            return self.play(Action::Shift(by));
        }
        let to = (self.cursor as isize + by).clamp(0, CARDS as isize - 1) as usize;
        if g.locked() {
            g.tap(to);
        }
        self.cursor = to;
        Outcome::Redraw
    }
}
