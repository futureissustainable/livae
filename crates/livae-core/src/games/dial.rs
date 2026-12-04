//! Dial: a bet on a real number. Two handles set the range it lies in, and a press says how sure you are that it
//! does. The narrower the range, the larger the stake.

use super::packs::dial::PROMPTS;
use super::sharp::{stake, Answer};
use super::{grouped, sharp};

/// How the ruler runs between its ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scale {
    /// In even steps of `step`, with a numbered tick every `major`.
    Even { step: f64, major: f64 },
    /// By ratio: as far from 10 to 100 as from 100 to 1,000. Values keep two figures.
    Log,
}

/// One bet. The truth lies well inside the ruler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prompt {
    pub q: &'static str,
    pub min: f64,
    pub max: f64,
    pub scale: Scale,
    /// After the number ("nm", "%"); empty for a year.
    pub unit: &'static str,
    pub answer: f64,
    /// How to get there in your head ("24 × 365 = 8,760"); empty where it is a fact to know.
    pub how: &'static str,
    pub why: &'static str,
}

/// The handles stay this share of the ruler apart, so both can be held.
const GAP: f64 = 0.02;

/// `v` to two figures: 8,760 becomes 8,800.
fn two_figures(v: f64) -> f64 {
    let unit = 10f64.powf(v.log10().floor() - 1.0);
    (v / unit).round() * unit
}

impl Prompt {
    /// Where `v` lies along the ruler, 0 to 1.
    pub fn fraction(&self, v: f64) -> f64 {
        let f = match self.scale {
            Scale::Even { .. } => (v - self.min) / (self.max - self.min),
            Scale::Log => (v / self.min).ln() / (self.max / self.min).ln(),
        };
        f.clamp(0.0, 1.0)
    }

    /// The value at `f` along the ruler, on a step.
    pub fn at(&self, f: f64) -> f64 {
        let f = if f.is_finite() { f.clamp(0.0, 1.0) } else { 0.0 };
        match self.scale {
            Scale::Even { step, .. } => (self.min + ((self.max - self.min) * f / step).round() * step).min(self.max),
            Scale::Log => two_figures(self.min * (self.max / self.min).powf(f)).clamp(self.min, self.max),
        }
    }

    /// `v` moved by whole steps (on a log ruler: by its second figure).
    fn stepped(&self, v: f64, steps: i32) -> f64 {
        let v = match self.scale {
            Scale::Even { step, .. } => v + steps as f64 * step,
            Scale::Log => {
                let unit = 10f64.powf((v * 1.000001).log10().floor() - 1.0);
                two_figures((v + steps as f64 * unit).max(self.min))
            }
        };
        v.clamp(self.min, self.max)
    }

    /// A value as the readout shows it: "1947", "13.5", "8,849", "1.2M".
    pub fn format(&self, v: f64) -> String {
        let decimals = match self.scale {
            Scale::Even { step, .. } if step >= 1.0 => 0,
            Scale::Even { step, .. } if step >= 0.1 => 1,
            Scale::Even { .. } => 2,
            Scale::Log => {
                for (unit, name) in [(1e9, "B"), (1e6, "M")] {
                    if v >= unit * 0.9995 {
                        return format!("{}{name}", short(v / unit));
                    }
                }
                return short(v);
            }
        };
        let text = format!("{:.*}", decimals, v.abs());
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

    /// A numbered tick's label, short enough to stand close to its neighbours: "1965", "10", "300k".
    pub fn tick(&self, v: f64) -> String {
        if self.scale == Scale::Log && (9999.0..999_500.0).contains(&v) {
            return format!("{}k", short(v / 1000.0));
        }
        let label = self.format(v);
        label.strip_suffix(".00").or(label.strip_suffix(".0")).unwrap_or(&label).to_string()
    }

    /// The ruler's ticks as (value, weight): 2 a numbered tick, 1 and 0 the finer ones between.
    pub fn ticks(&self) -> Vec<(f64, u8)> {
        match self.scale {
            Scale::Even { major, .. } => {
                let span = self.max - self.min;
                let fine = if span / (major / 25.0) <= 160.0 { major / 25.0 } else { major / 5.0 };
                let on = |v: f64, unit: f64| ((v / unit) - (v / unit).round()).abs() < 1e-6;
                (0..=(span / fine).round() as usize)
                    .map(|k| self.min + k as f64 * fine)
                    .map(|v| (v, if on(v, major) { 2 } else if on(v, major / 5.0) { 1 } else { 0 }))
                    .collect()
            }
            Scale::Log => {
                let decades = (self.max / self.min).log10();
                let mut ticks = Vec::new();
                let mut unit = 10f64.powf(self.min.log10().floor());
                while unit <= self.max * 1.001 {
                    for k in 1..10 {
                        let v = unit * k as f64;
                        if v >= self.min * 0.999 && v <= self.max * 1.001 {
                            // Every 1 is numbered; the 3s too while there is room.
                            ticks.push((v, if k == 1 || (k == 3 && decades <= 3.1) { 2 } else { 1 }));
                        }
                    }
                    unit *= 10.0;
                }
                ticks
            }
        }
    }
}

/// Three figures at most, without a useless ".0": 1425 as "1,425", 1.25 as "1.25", 8.7 as "8.7".
fn short(v: f64) -> String {
    if v >= 99.95 {
        return grouped(v.round() as u64);
    }
    let text = format!("{:.*}", if v >= 9.995 { 1 } else { 2 }, v);
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Dial {
    prompt: &'static Prompt,
    /// The low and the high handle.
    range: [f64; 2],
    /// The handle the pointer last held: the arrow keys move it.
    hand: usize,
    answer: Option<Answer>,
}

impl Dial {
    pub fn count() -> usize {
        PROMPTS.len()
    }

    pub fn new(at: usize) -> Self {
        Self::with(&PROMPTS[at])
    }

    fn with(prompt: &'static Prompt) -> Self {
        Self { prompt, range: [prompt.at(0.3), prompt.at(0.7)], hand: 0, answer: None }
    }

    pub fn prompt(&self) -> &'static Prompt {
        self.prompt
    }

    pub fn range(&self) -> [f64; 2] {
        self.range
    }

    pub fn hand(&self) -> usize {
        self.hand
    }

    pub fn answer(&self) -> Option<Answer> {
        self.answer
    }

    /// Take the handle nearer to `f` along the ruler.
    pub fn grab(&mut self, f: f64) {
        let [lo, hi] = self.range.map(|v| self.prompt.fraction(v));
        self.hand = if (f - lo).abs() < (f - hi).abs() || f < lo { 0 } else { 1 };
    }

    pub fn swap_hand(&mut self) {
        self.hand = 1 - self.hand;
    }

    /// Put the held handle at `v`, kept off the other one.
    fn put(&mut self, v: f64) -> bool {
        if self.answer.is_some() {
            return false;
        }
        let p = self.prompt;
        let other = p.fraction(self.range[1 - self.hand]);
        // A hair of slack, so a step that lands on the gap itself still counts.
        let free = if self.hand == 0 { p.fraction(v) <= other - GAP + 1e-9 } else { p.fraction(v) >= other + GAP - 1e-9 };
        let v = if free { v } else { p.at(if self.hand == 0 { other - GAP } else { other + GAP }) };
        let moved = v != self.range[self.hand];
        self.range[self.hand] = v;
        moved
    }

    /// A press or a drag at `f` along the ruler.
    pub fn drag(&mut self, f: f64) -> bool {
        self.put(self.prompt.at(f))
    }

    pub fn nudge(&mut self, steps: i32) -> bool {
        self.put(self.prompt.stepped(self.range[self.hand], steps))
    }

    /// The share of the full stake the range is worth: 1 less its width.
    pub fn share(&self) -> f64 {
        1.0 - (self.prompt.fraction(self.range[1]) - self.prompt.fraction(self.range[0]))
    }

    pub fn inside(&self) -> bool {
        // The truth may have more figures than the readout: a range that reads "1,400 to 1,425" holds 1,425.
        let slack = (self.range[1] - self.range[0]) * 1e-6;
        self.prompt.answer >= self.range[0] - slack && self.prompt.answer <= self.range[1] + slack
    }

    /// What a confidence wins or costs on this range.
    pub fn stakes(&self, level: usize) -> (i32, i32) {
        stake(level, self.share())
    }

    /// Stake a confidence on the range: the answer is locked.
    pub fn stake(&mut self, level: usize) -> bool {
        if self.answer.is_some() || level >= sharp::SURE.len() {
            return false;
        }
        self.answer = Some(Answer::staked(self.inside(), level, self.share()));
        true
    }

    pub fn time_up(&mut self) {
        self.answer.get_or_insert(Answer::LATE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn the_pack_is_sound() {
        assert!(PROMPTS.len() >= 70, "{} bets", PROMPTS.len());
        assert_eq!(PROMPTS.iter().map(|p| p.q.to_lowercase()).collect::<HashSet<_>>().len(), PROMPTS.len(), "a question is used twice");
        for p in PROMPTS {
            let name = p.q;
            assert!(p.min < p.max && p.q.ends_with('?') && p.why.ends_with('.'), "{name}");
            // The truth lies off the ends, and can be caught in a narrow range.
            let f = p.fraction(p.answer);
            assert!((0.03..=0.97).contains(&f), "{name}: the truth lies at {f:.2} of the ruler");
            let mut g = Dial::with(p);
            for (hand, to) in [(1, 1.0), (0, f - 0.03), (1, f + 0.03)] {
                g.hand = hand;
                g.drag(to);
            }
            assert!(g.inside() && g.share() > 0.9, "{name}: {:?} around {}", g.range(), p.answer);
            // The readout of both ends, at their longest, is short enough for the panel (the layout test measures it).
            let majors = p.ticks().iter().filter(|t| t.1 == 2).count();
            assert!((3..=9).contains(&majors) && p.ticks().len() <= 161, "{name}: {majors} numbered ticks of {}", p.ticks().len());
            match p.scale {
                Scale::Even { step, major } => {
                    let on = |v: f64, unit: f64| ((v / unit) - (v / unit).round()).abs() < 1e-6;
                    assert!(on(p.answer - p.min, step) && on(p.max - p.min, step), "{name}: the truth and the end lie on a step");
                    assert!(on(p.min, major) && on(p.max, major), "{name}: the ruler starts and ends on a numbered tick");
                }
                Scale::Log => assert!(p.min > 0.0 && (100.0..=1.1e5).contains(&(p.max / p.min)), "{name}"),
            }
        }
        // The sums that are written out come to the answer.
        let sums = PROMPTS.iter().filter_map(|p| Some((p, crate::calc::evaluate(&p.how.split_once(" = ")?.0.replace(',', "").replace('−', "-"))?.parse::<f64>().ok()?)));
        let checked = sums.inspect(|(p, v)| assert!((v / p.answer - 1.0).abs() < 0.005, "{}: {v}", p.how)).count();
        assert!(checked >= 12, "{checked} sums checked");
        let count = |f: fn(&Prompt) -> bool| PROMPTS.iter().filter(|p| f(p)).count();
        assert!(count(|p| !p.how.is_empty()) >= 18, "numbers to work out");
        assert!(count(|p| p.scale == Scale::Log) >= 25, "rulers by ratio");
    }

    const HEAT: Prompt = Prompt { q: "?", min: 100.0, max: 100000.0, scale: Scale::Log, unit: "kWh", answer: 1425.0, how: "", why: "" };
    const YEAR: Prompt = Prompt { q: "?", min: 1850.0, max: 2000.0, scale: Scale::Even { step: 1.0, major: 25.0 }, unit: "", answer: 1947.0, how: "", why: "" };
    const RATE: Prompt = Prompt { q: "?", min: 0.0, max: 40.0, scale: Scale::Even { step: 0.1, major: 10.0 }, unit: "%", answer: 14.8, how: "", why: "" };
    const COLD: Prompt = Prompt { q: "?", min: -400.0, max: 0.0, scale: Scale::Even { step: 1.0, major: 100.0 }, unit: "°C", answer: -273.0, how: "", why: "" };

    #[test]
    fn both_rulers_place_round_and_read() {
        assert!((HEAT.fraction(1000.0) - 1.0 / 3.0).abs() < 1e-9 && (YEAR.fraction(1925.0) - 0.5).abs() < 1e-9);
        assert_eq!((HEAT.at(1.0 / 3.0).round(), HEAT.at(0.0), HEAT.at(9.0), YEAR.at(0.5), YEAR.at(f64::NAN)), (1000.0, 100.0, 100000.0, 1925.0, 1850.0));
        assert_eq!((two_figures(8760.0).round(), two_figures(1425.0).round()), (8800.0, 1400.0));
        assert_eq!((HEAT.stepped(1000.0, 1).round(), HEAT.stepped(1000.0, 10).round(), HEAT.stepped(100.0, -5), YEAR.stepped(2000.0, 3)), (1100.0, 2000.0, 100.0, 2000.0));
        assert_eq!((YEAR.format(1947.0), RATE.with_unit(14.8), COLD.with_unit(-273.0), COLD.format(0.0)), ("1947".into(), "14.8%".into(), "−273°C".into(), "0".into()));
        assert_eq!([1425.0, 8.7, 10.0, 99.0, 625000.0, 1e6, 19_053_815.0, 31_536_000.0, 2e9].map(|v| HEAT.format(v)), ["1,425", "8.7", "10", "99", "625,000", "1M", "19.1M", "31.5M", "2B"]);
        assert_eq!([100.0, 3000.0, 10000.0, 300000.0, 1e6].map(|v| HEAT.tick(v)), ["100", "3,000", "10k", "300k", "1M"]);
        assert_eq!((YEAR.tick(1850.0), RATE.tick(10.0)), ("1850".into(), "10".into()));
        let t = YEAR.ticks();
        assert_eq!((t.len(), t[0], t[25], t[5], t[1]), (151, (1850.0, 2), (1875.0, 2), (1855.0, 1), (1851.0, 0)));
        assert_eq!(HEAT.ticks().iter().filter(|t| t.1 == 2).map(|t| t.0.round()).collect::<Vec<_>>(), [100.0, 300.0, 1000.0, 3000.0, 10000.0, 30000.0, 100000.0]);
    }

    #[test]
    fn the_handles_never_cross_and_the_stake_follows_the_width() {
        let mut g = Dial::with(&YEAR);
        assert_eq!(g.range(), [1895.0, 1955.0]);
        assert!((g.share() - 0.6).abs() < 1e-9);
        // A press takes the nearer handle; a drag past the other one stops beside it.
        g.grab(0.35);
        assert_eq!(g.hand(), 0);
        assert!(g.drag(1.0) && !g.drag(1.0));
        assert_eq!(g.range(), [1952.0, 1955.0]);
        g.grab(0.99);
        assert_eq!(g.hand(), 1);
        assert!(g.nudge(1) && g.drag(1.0) && !g.nudge(1));
        g.grab(0.0);
        g.drag(0.0);
        // The whole ruler holds the truth for certain, and pays nothing at any confidence.
        assert_eq!((g.range(), g.inside(), g.stakes(0), g.stakes(2)), ([1850.0, 2000.0], true, (0, 0), (0, 0)));

        let mut g = Dial::with(&HEAT);
        g.drag(HEAT.fraction(1300.0));
        g.swap_hand();
        g.drag(HEAT.fraction(1600.0));
        assert_eq!((g.range().map(f64::round), g.inside()), ([1300.0, 1600.0], true));
        assert_eq!(g.stakes(1), (58, -48));
        assert!(g.stake(1) && !g.stake(2) && !g.drag(0.0) && !g.nudge(1));
        assert_eq!(g.answer(), Some(Answer { ok: true, points: 58, sure: Some(80) }));
        let mut g = Dial::with(&COLD);
        g.time_up();
        assert_eq!((g.answer(), g.stake(0)), (Some(Answer::LATE), false));
    }
}
