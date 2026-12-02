//! Dial: three estimates a day. A real number is asked for, a needle is set on a ruler, and the lock shows the true
//! value, how far off the guess was and what it scored: 100 on the mark, falling to 0 at the prompt's tolerance.

use chrono::NaiveDate;

use super::packs::dial::PROMPTS;
use super::{grouped, rotation, Topic};

pub const ROUNDS: usize = 3;
pub const MAX_POINTS: u32 = 100;

/// One estimate: the ruler runs from `min` to `max` in steps of `step`, with a numbered tick every `major`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prompt {
    pub topic: Topic,
    pub q: &'static str,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub major: f64,
    /// After the number ("nm", "%"); empty for a year.
    pub unit: &'static str,
    pub answer: f64,
    /// A guess this far off scores nothing.
    pub tol: f64,
    pub why: &'static str,
}

impl Prompt {
    /// `v` on the ruler: inside it, on a step.
    pub fn snap(&self, v: f64) -> f64 {
        let v = if v.is_finite() { v } else { self.min };
        let steps = ((v.clamp(self.min, self.max) - self.min) / self.step).round();
        (self.min + steps * self.step).clamp(self.min, self.max)
    }

    /// Where the needle starts: the middle of the ruler.
    pub fn start(&self) -> f64 {
        self.snap((self.min + self.max) / 2.0)
    }

    /// Where `v` lies along the ruler, 0 to 1.
    pub fn fraction(&self, v: f64) -> f64 {
        ((v - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
    }

    fn decimals(&self) -> usize {
        if self.step >= 1.0 {
            0
        } else if self.step >= 0.1 {
            1
        } else {
            2
        }
    }

    /// A value as the readout shows it: "1947", "13.5", "8,849".
    pub fn format(&self, v: f64) -> String {
        let d = self.decimals();
        let text = format!("{:.*}", d, v.abs());
        let (whole, rest) = text.split_once('.').map_or((text.as_str(), ""), |(w, r)| (w, r));
        // Years read without a comma; other large numbers with one.
        let whole = if self.unit.is_empty() { whole.to_string() } else { grouped(whole.parse().unwrap_or(0)) };
        let sign = if v < 0.0 && text.chars().any(|c| ('1'..='9').contains(&c)) { "\u{2212}" } else { "" };
        if rest.is_empty() { format!("{sign}{whole}") } else { format!("{sign}{whole}.{rest}") }
    }

    /// A value with its unit: "1947", "13.5 nm", "14.8%", "23.4°".
    pub fn with_unit(&self, v: f64) -> String {
        let n = self.format(v);
        match self.unit {
            "" => n,
            u if u == "%" || u.starts_with('\u{00B0}') => format!("{n}{u}"),
            u => format!("{n} {u}"),
        }
    }

    /// How far off, in words: "11 years off", "5.2 points off", "3.5 nm off", "2.1° off"; "Exact" on the mark.
    pub fn off(&self, guess: f64) -> String {
        let d = (guess - self.answer).abs();
        let n = self.format(d);
        if n.chars().all(|c| !('1'..='9').contains(&c)) {
            return "Exact".to_string();
        }
        match self.off_unit() {
            u if u.starts_with('\u{00B0}') => format!("{n}{u} off"),
            "years" if n == "1" => "1 year off".to_string(),
            u => format!("{n} {u} off"),
        }
    }

    /// How the distance is named: "years", "points" for a percentage, else the unit.
    pub fn off_unit(&self) -> &'static str {
        match self.unit {
            "" => "years",
            "%" => "points",
            u => u,
        }
    }

    /// 100 on the mark, straight down to 0 at `tol`.
    pub fn points(&self, guess: f64) -> u32 {
        let off = (guess - self.answer).abs();
        (MAX_POINTS as f64 * (1.0 - off / self.tol).max(0.0)).round() as u32
    }

    /// The ruler's ticks as (value, weight): 2 a numbered major tick, 1 a fifth of it, 0 a twenty-fifth (left out
    /// when that would crowd the ruler).
    pub fn ticks(&self) -> Vec<(f64, u8)> {
        let span = self.max - self.min;
        let fine = if span / (self.major / 25.0) <= 160.0 { self.major / 25.0 } else { self.major / 5.0 };
        let n = (span / fine).round() as usize;
        let on = |v: f64, unit: f64| ((v / unit) - (v / unit).round()).abs() < 1e-6;
        (0..=n)
            .map(|k| {
                let v = self.min + k as f64 * fine;
                (v, if on(v, self.major) { 2 } else if on(v, self.major / 5.0) { 1 } else { 0 })
            })
            .collect()
    }
}

/// The three of `date`.
pub fn prompts(date: NaiveDate) -> [&'static Prompt; ROUNDS] {
    let i = rotation(date, "dial", PROMPTS.len(), ROUNDS);
    [&PROMPTS[i[0]], &PROMPTS[i[1]], &PROMPTS[i[2]]]
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dial {
    prompts: [&'static Prompt; ROUNDS],
    round: usize,
    value: f64,
    locked: bool,
    /// The points of each locked round.
    points: Vec<u32>,
}

impl Dial {
    pub fn new(date: NaiveDate) -> Self {
        Self::with(prompts(date))
    }

    pub fn with(prompts: [&'static Prompt; ROUNDS]) -> Self {
        Self { prompts, round: 0, value: prompts[0].start(), locked: false, points: Vec::new() }
    }

    pub fn prompt(&self) -> &'static Prompt {
        self.prompts[self.round]
    }

    /// 0 to 2.
    pub fn round(&self) -> usize {
        self.round
    }

    pub fn value(&self) -> f64 {
        self.value
    }

    pub fn locked(&self) -> bool {
        self.locked
    }

    pub fn points(&self) -> &[u32] {
        &self.points
    }

    pub fn total(&self) -> u32 {
        self.points.iter().sum()
    }

    pub fn finished(&self) -> bool {
        self.locked && self.round + 1 == ROUNDS
    }

    /// Set the needle (snapped to the ruler); nothing once locked.
    pub fn set(&mut self, v: f64) -> bool {
        let v = self.prompt().snap(v);
        let moved = !self.locked && v != self.value;
        if moved {
            self.value = v;
        }
        moved
    }

    /// Set the needle to a place along the ruler, 0 to 1 (a click or a drag).
    pub fn set_fraction(&mut self, f: f64) -> bool {
        let p = self.prompt();
        self.set(p.min + f.clamp(0.0, 1.0) * (p.max - p.min))
    }

    /// Move the needle by whole steps.
    pub fn nudge(&mut self, steps: i32) -> bool {
        self.set(self.value + steps as f64 * self.prompt().step)
    }

    /// Lock the guess: the points it scored.
    pub fn lock(&mut self) -> Option<u32> {
        if self.locked {
            return None;
        }
        self.locked = true;
        let pts = self.prompt().points(self.value);
        self.points.push(pts);
        Some(pts)
    }

    /// Guess minus truth, once locked: above zero is too high.
    pub fn delta(&self) -> Option<f64> {
        self.locked.then(|| self.value - self.prompt().answer)
    }

    /// The next round, once this one is locked and it is not the last.
    pub fn next_round(&mut self) -> bool {
        if !self.locked || self.finished() {
            return false;
        }
        self.round += 1;
        self.locked = false;
        self.value = self.prompt().start();
        true
    }

    /// "264/300".
    pub fn result(&self) -> Option<String> {
        self.finished().then(|| format!("{}/{}", self.total(), ROUNDS as u32 * MAX_POINTS))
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
    fn the_pack_has_forty_five_sound_estimates() {
        assert!(PROMPTS.len() >= 45, "{} estimates", PROMPTS.len());
        assert_eq!(PROMPTS.iter().map(|p| p.q.to_lowercase()).collect::<HashSet<_>>().len(), PROMPTS.len(), "a question is used twice");
        assert_eq!(PROMPTS.iter().map(|p| p.why).collect::<HashSet<_>>().len(), PROMPTS.len(), "a takeaway is used twice");
        for p in PROMPTS {
            let name = p.q;
            assert!(p.min < p.max && p.step > 0.0 && p.major > 0.0 && p.tol > 0.0, "{name}");
            assert!(p.answer > p.min && p.answer < p.max, "{name}: the truth must lie inside the ruler");
            assert!((p.snap(p.answer) - p.answer).abs() < 1e-9, "{name}: the truth must lie on a step");
            assert!((p.snap(p.max) - p.max).abs() < 1e-9, "{name}: the ruler must end on a step");
            assert!(p.points(p.start()) <= 60, "{name}: leaving the needle where it starts scores {}", p.points(p.start()));
            let whole = |v: f64| ((v / p.major) - (v / p.major).round()).abs() < 1e-9;
            assert!(whole(p.min) && whole(p.max), "{name}: the ruler must start and end on a numbered tick");
            // The edges score nothing or little, so the ruler does not give the answer away; a near guess still scores.
            assert!(p.tol <= (p.max - p.min) * 0.35 && p.tol >= 8.0 * p.step, "{name}: tolerance {}", p.tol);
            let ticks = p.ticks();
            let majors = ticks.iter().filter(|t| t.1 == 2).count();
            assert!((3..=9).contains(&majors) && ticks.len() <= 161, "{name}: {majors} numbered ticks of {}", ticks.len());
            assert!(ticks.iter().all(|t| t.0 >= p.min - 1e-9 && t.0 <= p.max + 1e-9));
            assert!((30..=100).contains(&p.q.chars().count()) && p.q.ends_with('?'), "{name}: {} characters", p.q.chars().count());
            assert!((40..=150).contains(&p.why.chars().count()) && p.why.ends_with('.'), "{name}: takeaway of {}", p.why.chars().count());
            assert!(!p.q.contains('\u{2014}') && !p.why.contains('\u{2014}'));
        }
        // A fair share of each kind: years, measures of the world, money.
        let count = |f: fn(&Prompt) -> bool| PROMPTS.iter().filter(|p| f(p)).count();
        assert!(count(|p| p.unit.is_empty()) >= 12, "years");
        assert!(count(|p| p.topic == Topic::Economy) >= 10, "economics");
        assert!(count(|p| !p.unit.is_empty() && p.topic != Topic::Economy) >= 15, "measures");
    }

    #[test]
    fn fifteen_days_use_every_estimate_once() {
        let mut seen = HashSet::new();
        for n in 0..(PROMPTS.len() / ROUNDS) as i64 {
            let three = prompts(day(n));
            assert_eq!(three, prompts(day(n)));
            assert!(three.iter().all(|p| seen.insert(p.q)), "day {n} repeats an estimate");
        }
        assert_eq!(seen.len(), PROMPTS.len() / ROUNDS * ROUNDS);
    }

    const YEAR: Prompt = Prompt {
        topic: Topic::Technology,
        q: "In which year did Bell Labs first show a working transistor?",
        min: 1850.0,
        max: 2000.0,
        step: 1.0,
        major: 25.0,
        unit: "",
        answer: 1947.0,
        tol: 30.0,
        why: "It replaced the vacuum tube. A modern phone chip holds billions of them.",
    };
    const LIGHT: Prompt = Prompt { topic: Topic::Technology, q: "?", min: 0.0, max: 400.0, step: 0.5, major: 100.0, unit: "nm", answer: 13.5, tol: 50.0, why: "." };
    const RATE: Prompt = Prompt { topic: Topic::Economy, q: "?", min: 0.0, max: 40.0, step: 0.1, major: 10.0, unit: "%", answer: 14.8, tol: 8.0, why: "." };
    const COLD: Prompt = Prompt { topic: Topic::Physics, q: "?", min: -400.0, max: 0.0, step: 1.0, major: 100.0, unit: "°C", answer: -273.0, tol: 80.0, why: "." };
    const LONG: Prompt = Prompt { topic: Topic::World, q: "?", min: 0.0, max: 10000.0, step: 50.0, major: 2000.0, unit: "km", answer: 6650.0, tol: 2000.0, why: "." };

    #[test]
    fn snapping_formatting_and_scoring() {
        assert_eq!((YEAR.snap(1946.6), YEAR.snap(1700.0), YEAR.snap(2500.0), YEAR.snap(f64::NAN)), (1947.0, 1850.0, 2000.0, 1850.0));
        assert_eq!((LIGHT.snap(13.3), LIGHT.snap(13.76)), (13.5, 14.0));
        assert!((RATE.snap(14.84) - 14.8).abs() < 1e-9);
        assert_eq!((YEAR.start(), LIGHT.start(), COLD.start()), (1925.0, 200.0, -200.0));
        assert_eq!((YEAR.fraction(1850.0), YEAR.fraction(1925.0), YEAR.fraction(2100.0)), (0.0, 0.5, 1.0));
        assert_eq!((YEAR.format(1947.0), LIGHT.format(13.5), LIGHT.format(200.0), RATE.format(14.8)), ("1947".into(), "13.5".into(), "200.0".into(), "14.8".into()));
        assert_eq!((COLD.format(-273.0), COLD.format(0.0), LONG.format(6650.0), LONG.format(10000.0)), ("−273".into(), "0".into(), "6,650".into(), "10,000".into()));
        assert_eq!((YEAR.off_unit(), RATE.off_unit(), LIGHT.off_unit()), ("years", "points", "nm"));
        assert_eq!((YEAR.with_unit(1947.0), LIGHT.with_unit(13.5), RATE.with_unit(14.8), COLD.with_unit(-273.0)), ("1947".into(), "13.5 nm".into(), "14.8%".into(), "−273°C".into()));
        assert_eq!((YEAR.off(1958.0), YEAR.off(1946.0), YEAR.off(1947.0), RATE.off(20.0), LIGHT.off(10.0), COLD.off(-270.0)), ("11 years off".into(), "1 year off".into(), "Exact".into(), "5.2 points off".into(), "3.5 nm off".into(), "3°C off".into()));
        // 11 years off with a tolerance of 30: 63 points, as in the design.
        assert_eq!((YEAR.points(1947.0), YEAR.points(1958.0), YEAR.points(1936.0), YEAR.points(1977.0), YEAR.points(1850.0)), (100, 63, 63, 0, 0));
        assert_eq!(LIGHT.points(38.5), 50);
        // The ruler: a numbered tick every 25 years, one in five between, every year marked.
        let t = YEAR.ticks();
        assert_eq!((t.len(), t[0], t[25], t[5], t[1]), (151, (1850.0, 2), (1875.0, 2), (1855.0, 1), (1851.0, 0)));
        assert_eq!(t.iter().filter(|x| x.1 == 2).count(), 7);
        assert_eq!(LONG.ticks().len(), 126);
    }

    #[test]
    fn three_rounds_lock_score_and_add_up() {
        let mut g = Dial::with([&YEAR, &LIGHT, &RATE]);
        assert_eq!((g.round(), g.value(), g.locked(), g.delta()), (0, 1925.0, false, None));
        assert!(!g.next_round(), "a round must be locked first");
        assert!(g.set_fraction(1.0));
        assert_eq!(g.value(), 2000.0);
        assert!(!g.nudge(1), "the ruler ends there");
        assert!(g.set(1957.0) && g.nudge(1));
        assert!(!g.set(1958.2), "the same step again is no move");
        assert_eq!(g.lock(), Some(63));
        assert_eq!((g.lock(), g.set(1900.0), g.nudge(-1)), (None, false, false));
        assert_eq!((g.delta(), g.total(), g.finished(), g.result()), (Some(11.0), 63, false, None));
        assert!(g.next_round());
        assert_eq!((g.round(), g.value(), g.locked()), (1, 200.0, false));
        g.set(13.5);
        assert_eq!(g.lock(), Some(100));
        assert!(g.next_round());
        g.set(12.8);
        assert_eq!(g.lock(), Some(75));
        assert!((g.delta().unwrap() + 2.0).abs() < 1e-9, "two points too low");
        assert!(g.finished() && !g.next_round());
        assert_eq!((g.points(), g.total()), (&[63, 100, 75][..], 238));
        assert_eq!(g.result().as_deref(), Some("238/300"));
    }
}
