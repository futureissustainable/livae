//! Verdict: five quick duels a day. Two things side by side, one question (which came first, which is larger),
//! one press. The reveal shows both values and how far apart they are.

use chrono::NaiveDate;

use super::packs::verdict::DUELS;
use super::{grouped, rotation, Rng, Topic};

pub const ROUNDS: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The larger value wins.
    Larger,
    /// The earlier year wins (years BC and "years ago" are negative).
    Earlier,
}

/// One side of a duel: its name, a line under it, its value and how the value reads ("12.9 kWh", "1876").
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Side {
    pub topic: Topic,
    pub title: &'static str,
    pub sub: &'static str,
    pub value: f64,
    pub shown: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Duel {
    pub q: &'static str,
    pub kind: Kind,
    pub a: Side,
    pub b: Side,
    /// What is compared, in a word or two ("Per kilogram", "Founded").
    pub axis: &'static str,
    pub why: &'static str,
}

impl Duel {
    /// 0 when `a` wins, 1 when `b` does.
    pub fn winner(&self) -> usize {
        let a_wins = match self.kind {
            Kind::Larger => self.a.value > self.b.value,
            Kind::Earlier => self.a.value < self.b.value,
        };
        if a_wins { 0 } else { 1 }
    }

    /// The gap in words: "About 48x more", "33 years earlier".
    pub fn gap(&self) -> String {
        let (hi, lo) = (self.a.value.max(self.b.value), self.a.value.min(self.b.value));
        match self.kind {
            Kind::Earlier => {
                let years = hi - lo;
                if years >= 1e6 {
                    format!("{} million years earlier", trim(years / 1e6))
                } else if years == 1.0 {
                    "1 year earlier".to_string()
                } else {
                    format!("{} years earlier", grouped(years.round() as u64))
                }
            }
            Kind::Larger => {
                let ratio = if lo > 0.0 { hi / lo } else { f64::INFINITY };
                if ratio < 2.0 {
                    format!("About {}% more", (((ratio - 1.0) * 100.0).round() as u64).max(1))
                } else if ratio < 10.0 {
                    format!("About {}x more", trim(ratio))
                } else if ratio < 1e6 {
                    format!("About {}x more", grouped(ratio.round() as u64))
                } else if ratio < 1e9 {
                    format!("About {} million times more", trim(ratio / 1e6))
                } else if ratio.is_finite() {
                    format!("About 10^{} times more", ratio.log10().round() as i64)
                } else {
                    "Far more".to_string()
                }
            }
        }
    }

    /// Where each side sits for the picture under the cards, 0 to 1 for (a, b). Larger: each bar's length against the
    /// bigger one (never shorter than a sliver). Earlier: each year's place on a line with a little room at the ends.
    pub fn picture(&self) -> (f32, f32) {
        let (a, b) = (self.a.value, self.b.value);
        match self.kind {
            Kind::Larger => {
                let top = a.max(b);
                let bar = |v: f64| if top > 0.0 { (v / top).clamp(0.02, 1.0) as f32 } else { 1.0 };
                (bar(a), bar(b))
            }
            Kind::Earlier => {
                let (lo, hi) = (a.min(b), a.max(b));
                let pad = ((hi - lo) * 0.25).max(1.0);
                let at = |v: f64| ((v - (lo - pad)) / (hi - lo + 2.0 * pad)) as f32;
                (at(a), at(b))
            }
        }
    }
}

/// 2.6 as "2.6", 3.04 as "3", 12.44 as "12.4".
fn trim(v: f64) -> String {
    let t = format!("{v:.1}");
    t.strip_suffix(".0").map(str::to_string).unwrap_or(t)
}

/// The five of `date`, with which of them are shown mirrored (so the answer is not always on one side).
pub fn duels(date: NaiveDate) -> [(&'static Duel, bool); ROUNDS] {
    let i = rotation(date, "verdict", DUELS.len(), ROUNDS);
    let mut rng = Rng::for_day(date, "verdict/sides");
    [0, 1, 2, 3, 4].map(|k| (&DUELS[i[k]], rng.chance(2)))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    duels: [(&'static Duel, bool); ROUNDS],
    round: usize,
    /// The side pressed this round: 0 left, 1 right.
    picked: Option<usize>,
    /// Right or wrong, round by round.
    results: Vec<bool>,
    streak: u32,
}

impl Verdict {
    pub fn new(date: NaiveDate) -> Self {
        Self::with(duels(date))
    }

    pub fn with(duels: [(&'static Duel, bool); ROUNDS]) -> Self {
        Self { duels, round: 0, picked: None, results: Vec::new(), streak: 0 }
    }

    pub fn round(&self) -> usize {
        self.round
    }

    pub fn duel(&self) -> &'static Duel {
        self.duels[self.round].0
    }

    /// The two sides as shown: left, right.
    pub fn sides(&self) -> [&'static Side; 2] {
        let (d, mirrored) = self.duels[self.round];
        if mirrored { [&d.b, &d.a] } else { [&d.a, &d.b] }
    }

    /// The side that wins, as shown: 0 left, 1 right.
    pub fn winner(&self) -> usize {
        let (d, mirrored) = self.duels[self.round];
        if mirrored { 1 - d.winner() } else { d.winner() }
    }

    /// The picture's two places in the order shown (see `Duel::picture`).
    pub fn picture(&self) -> (f32, f32) {
        let (d, mirrored) = self.duels[self.round];
        let (a, b) = d.picture();
        if mirrored { (b, a) } else { (a, b) }
    }

    pub fn picked(&self) -> Option<usize> {
        self.picked
    }

    pub fn results(&self) -> &[bool] {
        &self.results
    }

    /// Right answers in a row, up to now.
    pub fn streak(&self) -> u32 {
        self.streak
    }

    pub fn score(&self) -> usize {
        self.results.iter().filter(|r| **r).count()
    }

    pub fn finished(&self) -> bool {
        self.picked.is_some() && self.round + 1 == ROUNDS
    }

    /// Press a side: whether it was right. None once this round is answered.
    pub fn pick(&mut self, side: usize) -> Option<bool> {
        if self.picked.is_some() || side > 1 {
            return None;
        }
        let right = side == self.winner();
        self.picked = Some(side);
        self.results.push(right);
        self.streak = if right { self.streak + 1 } else { 0 };
        Some(right)
    }

    pub fn next_round(&mut self) -> bool {
        if self.picked.is_none() || self.finished() {
            return false;
        }
        self.round += 1;
        self.picked = None;
        true
    }

    /// "4/5".
    pub fn result(&self) -> Option<String> {
        self.finished().then(|| format!("{}/{ROUNDS}", self.score()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn day(n: i64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() + chrono::TimeDelta::days(n)
    }

    #[test]
    fn the_pack_has_sixty_duels_with_a_clear_winner() {
        assert!(DUELS.len() >= 60, "{} duels", DUELS.len());
        assert_eq!(DUELS.iter().map(|d| d.why).collect::<HashSet<_>>().len(), DUELS.len(), "a takeaway is used twice");
        let mut pairs = HashSet::new();
        for d in DUELS {
            let name = format!("{} / {}", d.a.title, d.b.title);
            let mut pair = [d.a.title.to_lowercase(), d.b.title.to_lowercase()];
            pair.sort();
            assert!(pairs.insert(pair), "{name}: the same two twice");
            assert!(d.a.value != d.b.value && d.a.value.is_finite() && d.b.value.is_finite(), "{name}: no winner");
            if d.kind == Kind::Larger {
                assert!(d.a.value > 0.0 && d.b.value > 0.0, "{name}");
            }
            assert!((12..=64).contains(&d.q.chars().count()) && d.q.ends_with('?'), "{name}: question of {}", d.q.chars().count());
            assert!((40..=150).contains(&d.why.chars().count()) && d.why.ends_with('.'), "{name}: takeaway of {}", d.why.chars().count());
            assert!((2..=22).contains(&d.axis.chars().count()), "{name}: {:?}", d.axis);
            for s in [&d.a, &d.b] {
                assert!((2..=24).contains(&s.title.chars().count()), "title does not fit its card: {}", s.title);
                assert!((2..=30).contains(&s.sub.chars().count()), "{}: {:?}", s.title, s.sub);
                assert!((1..=16).contains(&s.shown.chars().count()), "{}: {:?}", s.title, s.shown);
                assert!(!s.title.contains('\u{2014}') && !s.sub.contains('\u{2014}'));
            }
            assert!(!d.why.contains('\u{2014}') && !d.gap().is_empty());
            let (pa, pb) = d.picture();
            assert!((0.0..=1.0).contains(&pa) && (0.0..=1.0).contains(&pb) && pa != pb, "{name}: picture {pa} {pb}");
        }
        // Both kinds are well represented.
        let first = DUELS.iter().filter(|d| d.kind == Kind::Earlier).count();
        assert!(first >= 20 && DUELS.len() - first >= 20, "{first} of {} ask which came first", DUELS.len());
    }

    #[test]
    fn twelve_days_use_every_duel_once_and_both_sides_win() {
        let mut seen = HashSet::new();
        let (mut left, mut right) = (0, 0);
        for n in 0..(DUELS.len() / ROUNDS) as i64 {
            let five = duels(day(n));
            assert_eq!(five, duels(day(n)));
            for (d, mirrored) in five {
                assert!(seen.insert(d.q.to_string() + d.a.title), "day {n} repeats a duel");
                if (d.winner() == 0) != mirrored { left += 1 } else { right += 1 }
            }
        }
        assert!(left >= 15 && right >= 15, "{left} left, {right} right");
    }

    fn side(title: &'static str, value: f64, shown: &'static str) -> Side {
        Side { topic: Topic::Energy, title, sub: "sub", value, shown }
    }

    fn duel(kind: Kind, a: f64, b: f64) -> Duel {
        Duel { q: "?", kind, a: side("A", a, "a"), b: side("B", b, "b"), axis: "x", why: "." }
    }

    #[test]
    fn gaps_read_as_ratios_or_years() {
        let more = |a, b| duel(Kind::Larger, a, b).gap();
        assert_eq!(more(0.27, 12.9), "About 48x more");
        assert_eq!(more(2.5937, 2.6533), "About 2% more");
        assert_eq!(more(100.0, 100.4), "About 1% more");
        assert_eq!(more(30.0, 38.0), "About 27% more");
        assert_eq!(more(1.0, 3.6), "About 3.6x more");
        assert_eq!(more(1.0, 3.04), "About 3x more");
        assert_eq!(more(8.0, 24_000_000.0), "About 3 million times more");
        assert_eq!(more(1.0, 250_000.0), "About 250,000x more");
        assert_eq!(more(1e80, 1e120), "About 10^40 times more");
        let first = |a, b| duel(Kind::Earlier, a, b).gap();
        assert_eq!(first(1843.0, 1876.0), "33 years earlier");
        assert_eq!(first(1876.0, 1875.0), "1 year earlier");
        assert_eq!(first(-2560.0, -1650.0), "910 years earlier");
        assert_eq!(first(-450e6, -385e6), "65 million years earlier");
        assert_eq!(first(1096.0, 2600.0), "1,504 years earlier");
        // Who wins, and the picture.
        assert_eq!((duel(Kind::Larger, 1.0, 2.0).winner(), duel(Kind::Larger, 2.0, 1.0).winner()), (1, 0));
        assert_eq!((duel(Kind::Earlier, 1843.0, 1876.0).winner(), duel(Kind::Earlier, 1900.0, -5.0).winner()), (0, 1));
        assert_eq!(duel(Kind::Larger, 5.0, 10.0).picture(), (0.5, 1.0));
        assert_eq!(duel(Kind::Larger, 1.0, 1e9).picture(), (0.02, 1.0));
        let (a, b) = duel(Kind::Earlier, 1900.0, 1800.0).picture();
        assert!(b < a && b > 0.1 && a < 0.9, "{a} {b}");
    }

    #[test]
    fn five_rounds_keep_score_and_the_streak() {
        let d: &'static [Duel] = Box::leak(Box::new([duel(Kind::Larger, 1.0, 2.0), duel(Kind::Earlier, 1.0, 2.0)]));
        // Rounds: b wins, a wins (mirrored: shown right), b wins (mirrored: shown left), a wins, b wins.
        let mut g = Verdict::with([(&d[0], false), (&d[1], true), (&d[0], true), (&d[1], false), (&d[0], false)]);
        assert_eq!((g.winner(), g.sides()[0].title, g.picked(), g.streak()), (1, "A", None, 0));
        assert!(!g.next_round(), "answer first");
        assert_eq!(g.pick(2), None);
        assert_eq!(g.pick(1), Some(true));
        assert_eq!(g.pick(0), None, "one answer a round");
        assert!(g.next_round());
        assert_eq!((g.round(), g.winner(), g.sides()[0].title, g.picture().0 > g.picture().1), (1, 1, "B", true));
        assert_eq!(g.pick(1), Some(true));
        assert_eq!(g.streak(), 2);
        g.next_round();
        assert_eq!(g.winner(), 0);
        assert_eq!(g.pick(1), Some(false));
        assert_eq!((g.streak(), g.result()), (0, None));
        g.next_round();
        assert_eq!(g.pick(0), Some(true));
        g.next_round();
        assert_eq!(g.pick(1), Some(true));
        assert!(g.finished() && !g.next_round());
        assert_eq!((g.score(), g.streak(), g.results()), (4, 2, &[true, true, false, true, true][..]));
        assert_eq!(g.result().as_deref(), Some("4/5"));
    }
}
