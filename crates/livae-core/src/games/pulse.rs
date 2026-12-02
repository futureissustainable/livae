//! Pulse: an N-back round for working memory. Twenty squares light up one after another on a 3 × 3 grid; press
//! Match when the lit square is the one from two (or three) steps back. Each day's sequence holds six or seven
//! true matches, placed by the date.

use chrono::NaiveDate;

use super::Rng;

pub const STEPS: usize = 20;
pub const CELLS: usize = 9;
/// One step: the square is lit for `LIT_MS`, then the grid rests until `STEP_MS`.
pub const STEP_MS: u32 = 2000;
pub const LIT_MS: u32 = 1100;

/// The sequence of `date` for an `n`-back round (2 or 3): the squares 0 to 8, row by row.
pub fn sequence(date: NaiveDate, n: usize) -> [u8; STEPS] {
    let n = n.clamp(1, STEPS - 1);
    let mut rng = Rng::for_day(date, &format!("pulse/{n}"));
    let want = 6 + rng.below(2);
    let mut places: Vec<usize> = (n..STEPS).collect();
    rng.shuffle(&mut places);
    let matches = &places[..want];
    let mut seq = [0u8; STEPS];
    for i in 0..STEPS {
        seq[i] = if matches.contains(&i) {
            seq[i - n]
        } else {
            // Any square but the one that would make a match nobody planned.
            let avoid = (i >= n).then(|| seq[i - n]);
            loop {
                let c = rng.below(CELLS) as u8;
                if Some(c) != avoid {
                    break c;
                }
            }
        };
    }
    seq
}

/// How a step went, for its progress tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    /// Not shown yet (or showing now, not answered).
    Pending,
    /// No match, and rightly let pass.
    Passed,
    /// A match, caught.
    Hit,
    /// A match that went by.
    Missed,
    /// Match pressed on a square that was none.
    FalseAlarm,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pulse {
    date: NaiveDate,
    n: usize,
    seq: [u8; STEPS],
    /// The step showing (or, when paused before the start, about to show).
    at: usize,
    /// Milliseconds into the step.
    clock: u32,
    running: bool,
    started: bool,
    ticks: [Tick; STEPS],
    /// The latest thing worth saying: this step's press, or the last step's miss.
    said: Option<Tick>,
}

impl Pulse {
    pub fn new(date: NaiveDate) -> Self {
        Self::level(date, 2)
    }

    pub fn level(date: NaiveDate, n: usize) -> Self {
        let n = if n == 3 { 3 } else { 2 };
        Self { date, n, seq: sequence(date, n), at: 0, clock: 0, running: false, started: false, ticks: [Tick::Pending; STEPS], said: None }
    }

    /// 2 or 3.
    pub fn n(&self) -> usize {
        self.n
    }

    /// Switch between 2-back and 3-back: a new round on that level's sequence.
    pub fn set_level(&mut self, n: usize) -> bool {
        if n == self.n || !(2..=3).contains(&n) {
            return false;
        }
        *self = Self::level(self.date, n);
        true
    }

    pub fn sequence(&self) -> &[u8; STEPS] {
        &self.seq
    }

    pub fn running(&self) -> bool {
        self.running
    }

    pub fn started(&self) -> bool {
        self.started
    }

    pub fn finished(&self) -> bool {
        self.at >= STEPS
    }

    /// The step showing, counted from 1 ("7 / 20"); 0 before the start.
    pub fn step(&self) -> usize {
        if self.started { (self.at + 1).min(STEPS) } else { 0 }
    }

    /// The step being shown, as a place in the sequence.
    pub fn at(&self) -> Option<usize> {
        (self.started && !self.finished()).then_some(self.at)
    }

    pub fn ticks(&self) -> &[Tick; STEPS] {
        &self.ticks
    }

    pub fn said(&self) -> Option<Tick> {
        self.said
    }

    pub fn is_match(&self, i: usize) -> bool {
        i >= self.n && i < STEPS && self.seq[i] == self.seq[i - self.n]
    }

    /// The square lit right now.
    pub fn lit(&self) -> Option<u8> {
        self.at().filter(|_| self.clock < LIT_MS).map(|i| self.seq[i])
    }

    /// Play or pause; after the last step, play starts the round again.
    pub fn toggle(&mut self) {
        if self.finished() {
            *self = Self::level(self.date, self.n);
        }
        self.running = !self.running;
        self.started = true;
    }

    pub fn pause(&mut self) {
        self.running = false;
    }

    /// Time passing. True when something to draw changed.
    pub fn tick(&mut self, ms: u32) -> bool {
        if !self.running || self.finished() {
            return false;
        }
        let was_lit = self.clock < LIT_MS;
        self.clock += ms;
        let mut changed = was_lit != (self.clock < LIT_MS);
        while self.clock >= STEP_MS && !self.finished() {
            self.clock -= STEP_MS;
            if self.ticks[self.at] == Tick::Pending {
                let missed = self.is_match(self.at);
                self.ticks[self.at] = if missed { Tick::Missed } else { Tick::Passed };
                self.said = missed.then_some(Tick::Missed);
            } else {
                self.said = None;
            }
            self.at += 1;
            changed = true;
        }
        if self.finished() {
            self.running = false;
            self.clock = 0;
        }
        changed
    }

    /// Match pressed: true for a hit, false for a false alarm; None when it does not count (not running, or this
    /// step is already answered).
    pub fn press(&mut self) -> Option<bool> {
        let i = self.at().filter(|i| self.running && self.ticks[*i] == Tick::Pending)?;
        let hit = self.is_match(i);
        self.ticks[i] = if hit { Tick::Hit } else { Tick::FalseAlarm };
        self.said = Some(self.ticks[i]);
        Some(hit)
    }

    /// True matches in the sequence.
    pub fn matches(&self) -> usize {
        (0..STEPS).filter(|i| self.is_match(*i)).count()
    }

    fn count(&self, t: Tick) -> usize {
        self.ticks.iter().filter(|x| **x == t).count()
    }

    pub fn hits(&self) -> usize {
        self.count(Tick::Hit)
    }

    pub fn misses(&self) -> usize {
        self.count(Tick::Missed)
    }

    pub fn false_alarms(&self) -> usize {
        self.count(Tick::FalseAlarm)
    }

    /// "2-back · 6/7", with the false alarms when there were any.
    pub fn result(&self) -> Option<String> {
        if !self.finished() {
            return None;
        }
        let base = format!("{}-back \u{00B7} {}/{}", self.n, self.hits(), self.matches());
        Some(match self.false_alarms() {
            0 => base,
            f => format!("{base}, {f} false"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(n: i64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, 1).unwrap() + chrono::TimeDelta::days(n)
    }

    #[test]
    fn every_day_has_six_or_seven_matches_on_both_levels() {
        let mut distinct = std::collections::HashSet::new();
        for d in 0..366 {
            for n in [2, 3] {
                let s = sequence(day(d), n);
                assert_eq!(s, sequence(day(d), n));
                assert!(s.iter().all(|c| (*c as usize) < CELLS));
                let m = (n..STEPS).filter(|&i| s[i] == s[i - n]).count();
                assert!((6..=7).contains(&m), "day {d}, {n}-back: {m} matches in {s:?}");
                distinct.insert((n, s));
            }
        }
        assert!(distinct.len() > 720);
        assert_ne!(sequence(day(5), 2), sequence(day(5), 3));
    }

    /// Run a whole round, pressing Match on the steps in `press`.
    fn run(p: &mut Pulse, press: impl Fn(&Pulse, usize) -> bool) {
        p.toggle();
        for i in 0..STEPS {
            assert_eq!(p.at(), Some(i));
            assert_eq!(p.lit(), Some(p.sequence()[i]));
            p.tick(LIT_MS);
            assert_eq!(p.lit(), None, "the grid rests between squares");
            if press(p, i) {
                p.press();
            }
            p.tick(STEP_MS - LIT_MS);
        }
    }

    #[test]
    fn a_perfect_round_hits_every_match_and_nothing_else() {
        let mut p = Pulse::new(day(9));
        assert_eq!((p.n(), p.step(), p.started(), p.lit(), p.press()), (2, 0, false, None, None));
        assert!(!p.tick(5000), "nothing moves before Play");
        run(&mut p, |p, i| p.is_match(i));
        assert!(p.finished() && !p.running());
        assert_eq!((p.hits(), p.misses(), p.false_alarms()), (p.matches(), 0, 0));
        assert_eq!(p.result(), Some(format!("2-back · {0}/{0}", p.matches())));
        assert!(p.ticks().iter().all(|t| matches!(t, Tick::Hit | Tick::Passed)));
        assert_eq!(p.step(), STEPS);
    }

    #[test]
    fn misses_and_false_alarms_are_counted_once_a_step() {
        let mut p = Pulse::level(day(9), 3);
        assert_eq!(p.n(), 3);
        // Press on every step: all matches hit, every other step a false alarm.
        run(&mut p, |_, _| true);
        assert_eq!(p.hits(), p.matches());
        assert_eq!(p.false_alarms(), STEPS - p.matches());
        assert_eq!(p.result(), Some(format!("3-back · {0}/{0}, {1} false", p.matches(), STEPS - p.matches())));

        // Press on nothing: every match is missed, and said so as it goes by.
        let mut q = Pulse::new(day(9));
        q.toggle();
        let first = (0..STEPS).find(|i| q.is_match(*i)).unwrap();
        q.tick(STEP_MS * first as u32);
        assert_eq!(q.at(), Some(first));
        assert_eq!(q.press(), Some(true));
        assert_eq!(q.press(), None, "one answer a step");
        assert_eq!(q.said(), Some(Tick::Hit));
        q.tick(STEP_MS * (STEPS - first) as u32);
        assert!(q.finished());
        assert_eq!((q.hits(), q.misses()), (1, q.matches() - 1));
        assert_eq!(q.result(), Some(format!("2-back · 1/{}", q.matches())));
    }

    #[test]
    fn pausing_holds_the_step_and_levels_start_over() {
        let mut p = Pulse::new(day(3));
        p.toggle();
        p.tick(STEP_MS + 300);
        assert_eq!((p.at(), p.step()), (Some(1), 2));
        p.toggle();
        assert!(!p.running());
        assert!(!p.tick(60_000));
        assert_eq!(p.at(), Some(1));
        assert_eq!(p.press(), None, "paused: a press does not count");
        assert!(!p.set_level(2) && !p.set_level(4));
        assert!(p.set_level(3));
        assert_eq!((p.n(), p.started(), p.at()), (3, false, None));
        assert_eq!(p.sequence(), &sequence(day(3), 3));
        // After the last step, Play deals the same round again from the top.
        p.toggle();
        p.tick(STEP_MS * STEPS as u32);
        assert!(p.finished());
        p.toggle();
        assert_eq!((p.at(), p.running(), p.hits()), (Some(0), true, 0));
    }
}
