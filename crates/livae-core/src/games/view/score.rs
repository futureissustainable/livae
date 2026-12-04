//! The day's summary: the score, how each round went, the last seven days, and whether "80% sure" is right 80% of the
//! time.

use super::run::signed;
use super::*;
use crate::games::sharp::{Tally, ENOUGH, SURE};
use chrono::{Datelike, TimeDelta, Weekday};

pub(super) const H: f32 = 620.0;
const ROWS_Y: f32 = 156.0;
const ROW_H: f32 = 44.0;
const CARDS_Y: f32 = 308.0;
const CARD_W: f32 = 246.0;
const CARD_H: f32 = 224.0;

/// The confidence that says most about today's habit: the staked level whose rounds lie furthest off in all, once
/// there are enough of them.
fn telling(said: &[Tally; 3]) -> Option<(u8, u32)> {
    let staked: u32 = said.iter().map(|t| t.n).sum();
    let gap = |i: usize| (said[i].right as f32 * 100.0 - said[i].n as f32 * SURE[i] as f32).abs();
    (0..3).filter(|i| staked >= ENOUGH && said[*i].n >= 3).max_by(|a, b| gap(*a).total_cmp(&gap(*b))).and_then(|i| said[i].percent().map(|right| (SURE[i], right)))
}

/// What happened lies close enough to what was said.
pub(super) fn true_to_word(sure: u8, right: u32) -> bool {
    right.abs_diff(sure as u32) <= 8
}

impl Session {
    pub(super) fn score(&self, s: &mut Scene) {
        let (log, date) = (&self.log, self.date);
        let total = log.score(date).unwrap_or(0);
        let week: [Option<i32>; 7] = std::array::from_fn(|i| log.score(date - TimeDelta::days(6 - i as i64)));
        let others: Vec<i32> = week[..6].iter().flatten().copied().collect();

        let big = signed(total);
        let bw = FIGURE.width(&big).ceil();
        s.text(big, PAD, 72.0, bw + 2.0, 64.0, FIGURE, TEXT, Align::Left);
        let best = others.len() >= 2 && others.iter().all(|o| total > *o);
        s.text(if best { "points, your best in a week" } else { "points today" }, PAD + bw + 12.0, 98.0, 300.0, 24.0, ROW, SECONDARY, Align::Left);

        for (i, r) in log.today(date).into_iter().enumerate() {
            let y = ROWS_Y + i as f32 * ROW_H;
            let Some(id) = GameId::from_id(&r.game) else { continue };
            if i > 0 {
                s.line(PAD, y, W - PAD, y, 1.0, LINE);
            }
            s.icon(id.icon(), PAD, y + 14.0, 16.0, SECONDARY);
            let tw = BODY_STRONG.width(id.title()).ceil();
            s.text(id.title(), PAD + 30.0, y, tw + 2.0, ROW_H, BODY_STRONG, TEXT, Align::Left);
            s.text(r.note(), PAD + 30.0 + tw + 12.0, y, 300.0, ROW_H, BODY, SECONDARY, Align::Left);
            s.text(signed(r.points), W - PAD - 80.0, y, 80.0, ROW_H, BODY_STRONG.figures(), if r.points > 0 { GREEN } else { AMBER }, Align::Right);
        }

        for x in [PAD, W - PAD - CARD_W] {
            s.fill(x, CARDS_Y, CARD_W, CARD_H, R_PANEL, Color::black(0.40));
            s.stroke(x, CARDS_Y, CARD_W, CARD_H, R_PANEL, 1.0, Color::white(0.06));
        }
        self.days(s, PAD, &week);
        self.calibration(s, W - PAD - CARD_W, &log.said(None, date));
    }

    /// The last seven days as bars, today lit, and how the week compares.
    fn days(&self, s: &mut Scene, x: f32, week: &[Option<i32>; 7]) {
        s.text("Last 7 days", x + 16.0, CARDS_Y + 12.0, CARD_W - 32.0, 22.0, BODY_STRONG, TEXT, Align::Left);
        let most = week.iter().flatten().copied().max().unwrap_or(0).max(60) as f32;
        let (base, room) = (CARDS_Y + 160.0, 108.0);
        for (i, v) in week.iter().enumerate() {
            let (bx, w) = (x + 16.0 + i as f32 * 31.0, 24.0);
            let h = v.map_or(2.0, |v| (v as f32 / most * room).max(4.0).round());
            let color = match v {
                None => Color::white(0.14),
                Some(_) if i == 6 => ACTION,
                Some(_) => Color::white(0.34),
            };
            s.fill(bx, base - h, w, h, if h > 8.0 { 4.0 } else { 1.0 }, color);
            let day = match (self.date - TimeDelta::days(6 - i as i64)).weekday() {
                Weekday::Mon => "M",
                Weekday::Tue | Weekday::Thu => "T",
                Weekday::Wed => "W",
                Weekday::Fri => "F",
                Weekday::Sat | Weekday::Sun => "S",
            };
            s.text(day, bx, base + 6.0, w, 18.0, SMALL, if i == 6 { TEXT } else { SECONDARY }, Align::Center);
        }
        let weekly = self.log.weekly(None, self.date);
        let line = match (weekly[WEEKS - 1], weekly[WEEKS - 2]) {
            (Some(now), Some(before)) => format!("{} a round, {} the week before", signed(now.round() as i32), signed(before.round() as i32)),
            (Some(now), None) => format!("{} a round", signed(now.round() as i32)),
            _ => return,
        };
        s.text(line, x + 16.0, CARDS_Y + 192.0, CARD_W - 32.0, 20.0, SMALL.figures(), SECONDARY, Align::Left);
    }

    /// Said against true: a point for each confidence, on the dashed line when it keeps its word.
    fn calibration(&self, s: &mut Scene, x: f32, said: &[Tally; 3]) {
        let staked: u32 = said.iter().map(|t| t.n).sum();
        match telling(said) {
            Some((sure, right)) => {
                let color = if true_to_word(sure, right) { GREEN } else { AMBER };
                let parts = [("You say ".to_string(), SECONDARY, BODY), (format!("{sure}%"), TEXT, BODY_STRONG), (", you are right ".to_string(), SECONDARY, BODY), (format!("{right}%"), color, BODY_STRONG)];
                let mut tx = x + 16.0;
                for (text, ink, style) in parts {
                    let style = Style { size: 14.0, ..style };
                    let w = style.width(&text);
                    s.text(text, tx, CARDS_Y + 12.0, w + 2.0, 22.0, style, ink, Align::Left);
                    tx += w;
                }
            }
            None => s.text("How often you are right", x + 16.0, CARDS_Y + 12.0, CARD_W - 32.0, 22.0, BODY_STRONG, TEXT, Align::Left),
        }
        let (left, base, w, h) = (x + 24.0, CARDS_Y + 160.0, CARD_W - 48.0, 108.0);
        // Confidence across from 40 to 100, right answers up from 0 to 100.
        let px = |sure: f32| left + (sure - 40.0) / 60.0 * w;
        let py = |right: f32| base - right / 100.0 * h;
        s.line(left, base, left + w, base, 1.0, Color::white(0.16));
        for k in 0..15 {
            let (a, b) = (40.0 + k as f32 * 4.0, 42.0 + k as f32 * 4.0);
            s.line(px(a), py(a), px(b), py(b), 1.0, Color::white(0.30));
        }
        let points: Vec<(f32, f32, Color)> = SURE.into_iter().zip(said).filter_map(|(sure, t)| t.percent().map(|right| (px(sure as f32), py(right as f32), if true_to_word(sure, right) { GREEN } else { AMBER }))).collect();
        for p in points.windows(2) {
            s.line(p[0].0, p[0].1, p[1].0, p[1].1, 2.0, Color::white(0.9));
        }
        for (cx, cy, color) in points {
            s.fill(cx - 7.0, cy - 7.0, 14.0, 14.0, 7.0, Color::rgb([0x08, 0x08, 0x09]));
            s.fill(cx - 5.0, cy - 5.0, 10.0, 10.0, 5.0, color);
        }
        for sure in SURE {
            s.text(format!("{sure}%"), px(sure as f32) - 20.0, base + 6.0, 40.0, 18.0, SMALL.figures(), SECONDARY, Align::Center);
        }
        let line = if staked < ENOUGH { format!("Shows after {ENOUGH} bets, {staked} so far") } else { format!("From {staked} bets in 90 days") };
        s.text(line, x + 16.0, CARDS_Y + 192.0, CARD_W - 32.0, 20.0, SMALL.figures(), SECONDARY, Align::Left);
    }

    pub(super) fn score_key(&mut self, key: Key) -> Outcome {
        if matches!(key, Key::Enter | Key::Space) { self.enter_proceeds() } else { Outcome::None }
    }
}
