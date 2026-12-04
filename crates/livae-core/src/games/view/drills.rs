//! All drills: a card for each with how often it goes right, how its weeks went and, where confidence is staked, how
//! true each level is; then the five older games, small, for fun.

use super::score::true_to_word;
use super::*;
use crate::games::sharp::SURE;

pub(super) const H: f32 = 640.0;
const CARDS_Y: f32 = 76.0;
const CARD_W: f32 = 246.0;
const CARD_H: f32 = 150.0;
const FUN_Y: f32 = CARDS_Y + 2.0 * CARD_H + 12.0 + 24.0;
const TILE_W: f32 = 162.0;
const TILE_H: f32 = 44.0;

/// What a drill asks, in a few words.
fn cue(id: GameId) -> &'static str {
    match id {
        GameId::Flaw => "One thing is wrong. Find it.",
        GameId::Dial => "A range, and how sure you are",
        GameId::Verdict => "Which is stronger, and why",
        _ => "Numbers on a live call",
    }
}

/// Every tile in the keyboard's order, with its row and where its middle lies.
fn tiles() -> Vec<(GameId, f32, f32, f32, f32)> {
    let cards = GameId::DRILLS.into_iter().enumerate().map(|(i, g)| (g, PAD + (i % 2) as f32 * (CARD_W + 12.0), CARDS_Y + (i / 2) as f32 * (CARD_H + 12.0), CARD_W, CARD_H));
    let fun = GameId::ARCHIVE.into_iter().enumerate().map(|(i, g)| (g, PAD + (i % 3) as f32 * (TILE_W + 9.0), FUN_Y + 30.0 + (i / 3) as f32 * (TILE_H + 8.0), TILE_W, TILE_H));
    cards.chain(fun).collect()
}

impl Session {
    pub(super) fn drills(&self, s: &mut Scene) {
        s.text("Just for fun", PAD, FUN_Y, 200.0, 20.0, LABEL, SECONDARY, Align::Left);
        for (i, (id, x, y, w, h)) in tiles().into_iter().enumerate() {
            let action = Action::Open(Place::Game(id));
            let hot = self.hot(action);
            let card = i < GameId::DRILLS.len();
            let radius = if card { R_PANEL } else { R_MENU };
            s.fill(x, y, w, h, radius, if hot { SURFACE_HOVER } else { SURFACE });
            s.stroke(x, y, w, h, radius, 1.0, Color::white(0.06));
            if card {
                self.drill_card(s, id, x, y, hot);
            } else {
                s.icon(id.icon(), x + 12.0, y + 14.0, 16.0, if hot { TEXT } else { TERTIARY });
                s.text(id.title(), x + 38.0, y, w - 70.0, h, LABEL, if hot { TEXT } else { SECONDARY }, Align::Left);
                if self.log.result(self.date, id).is_some() {
                    s.icon(Icon::Check, x + w - 28.0, y + 14.5, 15.0, GREEN);
                }
            }
            if self.keys && self.cursor == i {
                s.ring(x, y, w, h, radius);
            }
            s.hit(x, y, w, h, action);
        }
    }

    fn drill_card(&self, s: &mut Scene, id: GameId, x: f32, y: f32, hot: bool) {
        s.icon(id.icon(), x + 16.0, y + 17.0, 18.0, if hot { TEXT } else { SECONDARY });
        s.text(id.title(), x + 44.0, y + 14.0, 100.0, 24.0, Style::new(17.0, Weight::Medium, 24.0), TEXT, Align::Left);
        let right = self.log.right(id, self.date);
        if let Some(percent) = right.percent() {
            s.text(format!("{percent}% right"), x + 130.0, y + 14.0, CARD_W - 146.0, 24.0, LABEL.figures(), SECONDARY, Align::Right);
        }
        s.text(cue(id), x + 16.0, y + 42.0, CARD_W - 32.0, 20.0, LABEL, TERTIARY, Align::Left);

        // The weeks on the left; on the right, for each confidence, a gauge with a notch at what was said and a dot at
        // what came true.
        let stakes = matches!(id, GameId::Flaw | GameId::Dial);
        let said = self.log.said(Some(id), self.date);
        let gauges = stakes && said.iter().any(|t| t.percent().is_some());
        let weekly = self.log.weekly(Some(id), self.date);
        if right.n > 0 {
            let w = if gauges { 88.0 } else { CARD_W - 40.0 };
            s.trend(x + 20.0, y + 84.0, w, 42.0, &weekly, (-40.0, 70.0), ACTION);
        } else {
            // Not played yet: the line its weeks will rise from.
            for k in 0..24 {
                s.line(x + 18.0 + k as f32 * 9.0, y + 110.0, x + 21.0 + k as f32 * 9.0, y + 110.0, 1.5, Color::white(0.14));
            }
        }
        if !gauges {
            return;
        }
        for (i, (sure, t)) in SURE.into_iter().zip(said).enumerate() {
            let (cx, top, h) = (x + 144.0 + i as f32 * 36.0, y + 78.0, 40.0);
            let at = |p: f32| top + h * (1.0 - p / 100.0);
            s.fill(cx - 1.0, top, 2.0, h, 1.0, Color::white(0.12));
            s.line(cx - 6.0, at(sure as f32), cx + 6.0, at(sure as f32), 1.0, Color::white(0.45));
            if let Some(right) = t.percent() {
                s.fill(cx - 4.0, at(right as f32) - 4.0, 8.0, 8.0, 4.0, if true_to_word(sure, right) { GREEN } else { AMBER });
            }
            s.text(sure.to_string(), cx - 16.0, y + 122.0, 32.0, 18.0, SMALL.figures(), TERTIARY, Align::Center);
        }
    }

    pub(super) fn drills_key(&mut self, key: Key) -> Outcome {
        let tiles = tiles();
        let at = self.cursor.min(tiles.len() - 1);
        let (id, x, y, w, _) = tiles[at];
        let mid = x + w / 2.0;
        // The nearest tile in the row above or below.
        let row = |down: bool| {
            let next = tiles.iter().map(|t| t.2).filter(|ty| if down { *ty > y } else { *ty < y }).min_by(|a, b| (a - y).abs().total_cmp(&(b - y).abs()))?;
            (0..tiles.len()).filter(|i| tiles[*i].2 == next).min_by(|a, b| (tiles[*a].1 + tiles[*a].3 / 2.0 - mid).abs().total_cmp(&(tiles[*b].1 + tiles[*b].3 / 2.0 - mid).abs()))
        };
        self.cursor = match key {
            Key::Enter | Key::Space => return self.turn_to(Place::Game(id)),
            Key::Left => at.saturating_sub(1),
            Key::Right => (at + 1).min(tiles.len() - 1),
            Key::Up => row(false).unwrap_or(at),
            Key::Down => row(true).unwrap_or(at),
            _ => return Outcome::None,
        };
        Outcome::Redraw
    }
}
