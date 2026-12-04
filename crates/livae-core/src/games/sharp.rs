//! Daily Sharp: three rounds a day, one each from three of the four drills, and practice rounds of any one of them.
//! This is also where confidence is paid and counted: what "80% sure" stakes, and how often it was right.

use std::collections::HashSet;
use std::path::Path;

use chrono::{NaiveDate, TimeDelta};

use super::dial::Dial;
use super::digits::Digits;
use super::flaw::Flaw;
use super::state::{key, GamesState, Round};
use super::verdict::Verdict;
use super::{day_index, deal, seed, GameId, Rng};

/// Rounds in a Daily Sharp, and in one go of practice.
pub const ROUNDS: usize = 3;
/// The confidences that can be staked, in percent.
pub const SURE: [u8; 3] = [50, 80, 95];
/// What each pays when right and costs when wrong.
const PAY: [(i32, i32); 3] = [(40, -10), (60, -50), (70, -130)];
/// Weeks in a trend.
pub const WEEKS: usize = 8;
/// Calibration says something from this many staked rounds on.
pub const ENOUGH: u32 = 10;

/// What confidence `level` wins or loses, with `share` (0 to 1) of the full stake. Which level pays best depends only
/// on how likely you are to be right (under two in three: 50; from about nine in ten: 95), so saying what you
/// believe is always the best play. Dial's share is how narrow the range is: the whole ruler at 95% pays nothing.
pub fn stake(level: usize, share: f64) -> (i32, i32) {
    let part = |p: i32| (p as f64 * share.clamp(0.0, 1.0)).round() as i32;
    (part(PAY[level].0), part(PAY[level].1))
}

/// How a round ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    pub ok: bool,
    pub points: i32,
    pub sure: Option<u8>,
}

impl Answer {
    /// The clock ran out with nothing staked.
    pub const LATE: Answer = Answer { ok: false, points: 0, sure: None };

    pub fn staked(ok: bool, level: usize, share: f64) -> Self {
        let (win, loss) = stake(level, share);
        Self { ok, points: if ok { win } else { loss }, sure: Some(SURE[level]) }
    }
}

/// One question of one drill, being answered.
#[derive(Clone, Debug, PartialEq)]
pub enum Drill {
    Flaw(Flaw),
    Dial(Dial),
    Verdict(Verdict),
    Digits(Digits),
}

/// How many questions (for Digits: kinds of question) a drill deals from.
fn pack(id: GameId) -> usize {
    match id {
        GameId::Flaw => Flaw::count(),
        GameId::Dial => Dial::count(),
        GameId::Verdict => Verdict::count(),
        GameId::Digits => Digits::count(),
        _ => 0,
    }
}

/// How often `id` was in a Daily Sharp before `date`: every fourth day it sits out.
fn dealt(id: GameId, date: NaiveDate) -> i64 {
    let (day, out) = (day_index(date), GameId::DRILLS.iter().position(|g| *g == id).unwrap_or(0) as i64);
    3 * day.div_euclid(4) + (0..day.rem_euclid(4)).filter(|d| *d != out).count() as i64
}

/// The three drills of `date`.
pub fn today(date: NaiveDate) -> [GameId; ROUNDS] {
    let out = day_index(date).rem_euclid(4) as usize;
    std::array::from_fn(|i| GameId::DRILLS[if i < out { i } else { i + 1 }])
}

impl Drill {
    fn new(id: GameId, at: usize, dice: Rng) -> Self {
        match id {
            GameId::Dial => Drill::Dial(Dial::new(at)),
            GameId::Verdict => Drill::Verdict(Verdict::new(at, dice)),
            GameId::Digits => Drill::Digits(Digits::new(at, dice)),
            _ => Drill::Flaw(Flaw::new(at)),
        }
    }

    /// The day's question: the same on every machine, and none twice until the pack is used up.
    fn daily(id: GameId, date: NaiveDate) -> Self {
        Self::new(id, deal(dealt(id, date), id.id(), pack(id)), Rng::for_day(date, id.id()))
    }

    /// A question to practise on: one never seen, else the one seen longest ago, and none that a Daily Sharp deals
    /// today or the next seven times.
    fn practice(id: GameId, date: NaiveDate, log: &GamesState) -> Self {
        let salt = format!("{}/{}/practice/{}", key(date), id.id(), log.rounds.len());
        let n = dealt(id, date);
        let soon: HashSet<usize> = (n..n + 8).map(|n| deal(n, id.id(), pack(id))).collect();
        let mut dice = Rng::new(seed(&salt));
        let order = dice.order(pack(id));
        let seen = |at: usize| {
            let q = Self::new(id, at, dice.clone()).question();
            log.rounds.iter().rposition(|r| r.game == id.id() && r.q == q).map_or(0, |i| i + 1)
        };
        let at = order.iter().copied().filter(|at| !soon.contains(at)).min_by_key(|at| seen(*at)).unwrap_or(0);
        Self::new(id, at, dice)
    }

    pub fn id(&self) -> GameId {
        match self {
            Drill::Flaw(_) => GameId::Flaw,
            Drill::Dial(_) => GameId::Dial,
            Drill::Verdict(_) => GameId::Verdict,
            Drill::Digits(_) => GameId::Digits,
        }
    }

    /// The question's name in the log: short, and the same as long as its text is.
    fn question(&self) -> String {
        let text = match self {
            Drill::Flaw(g) => g.item().why.0,
            Drill::Dial(g) => g.prompt().q,
            Drill::Verdict(g) => g.duel().why.0,
            Drill::Digits(g) => g.kind(),
        };
        format!("{:08x}", seed(text) as u32)
    }

    pub fn seconds(&self) -> u32 {
        match self {
            Drill::Flaw(_) | Drill::Dial(_) => 60,
            Drill::Verdict(_) => 45,
            Drill::Digits(_) => 30,
        }
    }

    /// How it ended; None while it is open.
    pub fn answer(&self) -> Option<Answer> {
        match self {
            Drill::Flaw(g) => g.answer(),
            Drill::Dial(g) => g.answer(),
            Drill::Verdict(g) => g.answer(),
            Drill::Digits(g) => g.answer(),
        }
    }

    /// The clock ran out: what is there counts, where a half answer can.
    fn time_up(&mut self) {
        match self {
            Drill::Flaw(g) => g.time_up(),
            Drill::Dial(g) => g.time_up(),
            Drill::Verdict(g) => g.time_up(),
            Drill::Digits(g) => g.time_up(),
        }
    }
}

/// Three rounds being played: the day's, or practice of one drill.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    daily: bool,
    ids: [GameId; ROUNDS],
    /// The rounds answered so far.
    done: Vec<Answer>,
    pub drill: Drill,
    left_ms: u32,
    /// The answer on screen is counted in `done` and was handed out for the log.
    counted: bool,
}

impl Run {
    /// The Daily Sharp of `date`, from the first round that is not in the log; None once all three are.
    pub fn daily(date: NaiveDate, log: &GamesState) -> Option<Self> {
        let ids = today(date);
        let done: Vec<Answer> = log.today(date).iter().map(|r| Answer { ok: r.ok, points: r.points, sure: r.sure }).collect();
        let drill = Drill::daily(*ids.get(done.len())?, date);
        Some(Self { daily: true, ids, done, left_ms: drill.seconds() * 1000, drill, counted: false })
    }

    pub fn practice(id: GameId, date: NaiveDate, log: &GamesState) -> Self {
        let drill = Drill::practice(id, date, log);
        Self { daily: false, ids: [id; ROUNDS], done: Vec::new(), left_ms: drill.seconds() * 1000, drill, counted: false }
    }

    pub fn is_daily(&self) -> bool {
        self.daily
    }

    pub fn done(&self) -> &[Answer] {
        &self.done
    }

    /// The round on screen, 0 to 2.
    pub fn at(&self) -> usize {
        self.done.len() - self.counted as usize
    }

    pub fn total(&self) -> i32 {
        self.done.iter().map(|a| a.points).sum()
    }

    /// Seconds left, and the share of the round's time they are.
    pub fn left(&self) -> (u32, f32) {
        (self.left_ms.div_ceil(1000), (self.left_ms as f32 / (self.drill.seconds() * 1000) as f32).min(1.0))
    }

    /// The round on screen is answered.
    pub fn answered(&self) -> bool {
        self.counted
    }

    pub fn finished(&self) -> bool {
        self.counted && self.done.len() == ROUNDS
    }

    /// Count an answer the moment it is there: the round to write down, once.
    pub fn settle(&mut self, date: NaiveDate) -> Option<Round> {
        if self.counted {
            return None;
        }
        let a = self.drill.answer()?;
        self.counted = true;
        self.done.push(a);
        Some(Round { day: key(date), game: self.drill.id().id().to_string(), q: self.drill.question(), sure: a.sure, ok: a.ok, points: a.points, daily: self.daily })
    }

    /// The next round, once this one is answered and it is not the last.
    pub fn next_round(&mut self, date: NaiveDate, log: &GamesState) -> bool {
        if !self.counted || self.finished() {
            return false;
        }
        let id = self.ids[self.done.len()];
        self.drill = if self.daily { Drill::daily(id, date) } else { Drill::practice(id, date, log) };
        self.left_ms = self.drill.seconds() * 1000;
        self.counted = false;
        true
    }

    /// Time passing; true when the clock moved.
    pub fn tick(&mut self, ms: u32) -> bool {
        if self.counted || self.left_ms == 0 {
            return false;
        }
        self.left_ms = self.left_ms.saturating_sub(ms);
        if let Drill::Digits(g) = &mut self.drill {
            g.set_left(self.left_ms.div_ceil(1000));
        }
        if self.left_ms == 0 {
            self.drill.time_up();
        }
        true
    }
}

impl Round {
    /// How it went, for the day's summary: "Found it, 80% sure".
    pub fn note(&self) -> String {
        let sure = self.sure.map_or(String::new(), |s| format!(", {s}% sure"));
        match (self.game.as_str(), self.ok) {
            ("flaw" | "dial", false) if self.sure.is_none() => "Out of time".into(),
            ("flaw", true) => format!("Found it{sure}"),
            ("flaw", false) => format!("Missed it{sure}"),
            ("dial", true) => format!("Inside your range{sure}"),
            ("dial", false) => format!("Outside your range{sure}"),
            ("verdict", true) if self.points > super::verdict::RIGHT => "Right, and the reason".into(),
            ("verdict", true) => "Right, other reason".into(),
            ("verdict", false) => "Not the stronger one".into(),
            (_, true) => "Within 2%".into(),
            (_, false) => "More than 2% off".into(),
        }
    }
}

/// Right answers out of all of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub n: u32,
    pub right: u32,
}

impl Tally {
    fn of<'a>(rounds: impl Iterator<Item = &'a Round>) -> Self {
        rounds.fold(Self::default(), |t, r| Self { n: t.n + 1, right: t.right + r.ok as u32 })
    }

    /// Right answers in percent; None before the third, when one answer would still swing it by a third.
    pub fn percent(self) -> Option<u32> {
        (self.n >= 3).then(|| (self.right as f32 * 100.0 / self.n as f32).round() as u32)
    }
}

/// How far what was said lies from what happened, over the staked rounds: 100 when "80% sure" is right 80% of the
/// time, and so on for each. None before `ENOUGH` rounds.
fn calibration(said: [Tally; 3]) -> Option<u32> {
    let n: u32 = said.iter().map(|t| t.n).sum();
    let gap: f32 = said.iter().zip(SURE).map(|(t, s)| (t.right as f32 * 100.0 - t.n as f32 * s as f32).abs()).sum();
    (n >= ENOUGH).then(|| (100.0 - gap / n as f32).round() as u32)
}

impl GamesState {
    /// The answered rounds of `date`'s Daily Sharp, in their order.
    pub fn today(&self, date: NaiveDate) -> Vec<&Round> {
        let day = key(date);
        today(date).iter().map_while(|g| self.rounds.iter().find(|r| r.daily && r.day == day && r.game == g.id())).collect()
    }

    /// The score of `date`'s Daily Sharp, once all three rounds are answered.
    pub fn score(&self, date: NaiveDate) -> Option<i32> {
        let rounds = self.today(date);
        (rounds.len() == ROUNDS).then(|| rounds.iter().map(|r| r.points).sum())
    }

    /// The rounds (of one drill, or all) of the `days` days that end with `until`.
    fn span(&self, game: Option<GameId>, until: NaiveDate, days: i64) -> impl Iterator<Item = &Round> {
        let (from, to) = (key(until - TimeDelta::days(days - 1)), key(until));
        self.rounds.iter().filter(move |r| r.day >= from && r.day <= to && game.is_none_or(|g| g.id() == r.game))
    }

    /// For each confidence, how many rounds of the last 90 days were staked on it and how many of those were right.
    pub fn said(&self, game: Option<GameId>, date: NaiveDate) -> [Tally; 3] {
        self.said_in(game, date, 90)
    }

    fn said_in(&self, game: Option<GameId>, until: NaiveDate, days: i64) -> [Tally; 3] {
        SURE.map(|s| Tally::of(self.span(game, until, days).filter(|r| r.sure == Some(s))))
    }

    /// How a drill's last 90 days went.
    pub fn right(&self, game: GameId, date: NaiveDate) -> Tally {
        Tally::of(self.span(Some(game), date, 90))
    }

    /// Average points a round, week by week; the last week ends with `date`.
    pub fn weekly(&self, game: Option<GameId>, date: NaiveDate) -> [Option<f32>; WEEKS] {
        weeks(date, |end| {
            let points: Vec<i32> = self.span(game, end, 7).map(|r| r.points).collect();
            (!points.is_empty()).then(|| points.iter().sum::<i32>() as f32 / points.len() as f32)
        })
    }
}

fn weeks(date: NaiveDate, f: impl Fn(NaiveDate) -> Option<f32>) -> [Option<f32>; WEEKS] {
    std::array::from_fn(|i| f(date - TimeDelta::days(7 * (WEEKS - 1 - i) as i64)))
}

/// What the evening note's card shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Card {
    /// Rounds answered today, and the score once all are.
    pub played: usize,
    pub score: Option<i32>,
    /// Calibration now (0 to 100) and as it stood at the end of each week, each over the four weeks before.
    pub calibration: Option<u32>,
    pub trend: [Option<f32>; WEEKS],
}

impl Card {
    pub fn load(path: &Path, date: NaiveDate) -> Self {
        Self::of(&GamesState::load(path), date)
    }

    pub fn of(log: &GamesState, date: NaiveDate) -> Self {
        let at = |end| calibration(log.said_in(None, end, 28));
        Self { played: log.today(date).len(), score: log.score(date), calibration: at(date), trend: weeks(date, |end| at(end).map(|c| c as f32)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(n: i64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 4).unwrap() + TimeDelta::days(n)
    }

    fn round(date: NaiveDate, game: GameId, sure: Option<u8>, ok: bool, points: i32, daily: bool) -> Round {
        Round { day: key(date), game: game.id().into(), q: String::new(), sure, ok, points, daily }
    }

    #[test]
    fn three_of_four_drills_a_day_each_sitting_out_every_fourth() {
        for n in 0..8 {
            let (t, later) = (today(day(n)), today(day(n + 4)));
            assert_eq!(t, later);
            assert_eq!(t.iter().collect::<HashSet<_>>().len(), 3);
        }
        for id in GameId::DRILLS {
            assert_eq!((0..4).filter(|n| today(day(*n)).contains(&id)).count(), 3, "{id:?}");
            // The count of times dealt goes up by one exactly on the days it plays.
            for n in -9..9 {
                assert_eq!(dealt(id, day(n + 1)) - dealt(id, day(n)), today(day(n)).contains(&id) as i64, "{id:?} on day {n}");
            }
        }
    }

    #[test]
    fn a_daily_question_never_repeats_until_the_pack_is_used_up() {
        for id in GameId::DRILLS {
            let len = pack(id);
            assert!(len >= 24, "{id:?} deals from {len}");
            let start = (0..).find(|n| dealt(id, day(*n)).rem_euclid(len as i64) == 0).unwrap();
            let seen: Vec<String> = (start..).filter(|n| today(day(*n)).contains(&id)).take(len).map(|n| Drill::daily(id, day(n)).question()).collect();
            assert_eq!(seen.iter().collect::<HashSet<_>>().len(), len, "{id:?}");
            assert_eq!(Drill::daily(id, day(3)), Drill::daily(id, day(3)), "the same day, the same question");
        }
    }

    #[test]
    fn practice_deals_what_was_not_seen_and_never_a_coming_daily_question() {
        for id in GameId::DRILLS {
            let mut log = GamesState::default();
            let soon: Vec<String> = (0..9).filter(|n| today(day(*n)).contains(&id)).map(|n| Drill::daily(id, day(n)).question()).collect();
            let mut seen = HashSet::new();
            let fresh = pack(id) - 8;
            for n in 0..fresh {
                let q = Drill::practice(id, day(0), &log).question();
                assert!(!soon.contains(&q), "{id:?} gives a daily question away");
                assert!(seen.insert(q.clone()), "{id:?} repeats after {n} of {fresh}");
                log.add(Round { q, ..round(day(0), id, None, true, 0, false) });
            }
            // All seen: the one seen longest ago comes back first.
            assert_eq!(Drill::practice(id, day(0), &log).question(), log.rounds[0].q, "{id:?}");
        }
    }

    #[test]
    fn saying_what_you_believe_pays_best_and_a_wide_range_pays_nothing() {
        // For every chance of being right, and any width, the best level is the honest one.
        let best = |p: f64, share: f64| {
            let worth = |l: usize| { let (w, x) = (PAY[l].0 as f64 * share, PAY[l].1 as f64 * share); p * w + (1.0 - p) * x };
            (0..3).max_by(|a, b| worth(*a).total_cmp(&worth(*b))).unwrap()
        };
        for share in [1.0, 0.5, 0.1] {
            assert_eq!([0.4, 0.5, 0.65, 0.7, 0.8, 0.87, 0.9, 0.95, 1.0].map(|p| best(p, share)), [0, 0, 0, 1, 1, 1, 2, 2, 2]);
        }
        assert_eq!((0..3).map(|l| stake(l, 1.0)).collect::<Vec<_>>(), PAY);
        assert_eq!((stake(2, 0.0), stake(2, 0.1), stake(1, 0.9)), ((0, 0), (7, -13), (54, -45)));
        // A narrow range at 80% beats nearly the whole ruler at 95%.
        assert!(stake(1, 0.9).0 > 7 * stake(2, 0.1).0);
        assert_eq!(Answer::staked(false, 2, 1.0), Answer { ok: false, points: -130, sure: Some(95) });
    }

    #[test]
    fn a_daily_run_goes_on_after_a_restart_and_ends_after_three() {
        let (date, mut log) = (day(0), GamesState::default());
        let mut points = 0;
        for n in 0..ROUNDS {
            // Built again from the log each time, as after a restart.
            let mut run = Run::daily(date, &log).unwrap();
            assert_eq!((run.at(), run.drill.id(), run.total(), run.finished()), (n, today(date)[n], points, false));
            assert!(run.settle(date).is_none() && !run.next_round(date, &log), "nothing answered yet");
            assert!(run.tick(run.drill.seconds() * 1000), "the clock ends the round");
            let round = run.settle(date).unwrap();
            assert!(round.daily && !round.ok && run.settle(date).is_none(), "counted once");
            assert_eq!((run.at(), run.finished(), run.tick(100)), (n, n == 2, false));
            points += round.points;
            assert!(log.add(round.clone()) && !log.add(round));
            assert_eq!(run.next_round(date, &log), n < 2);
        }
        assert_eq!((Run::daily(date, &log), log.score(date), log.today(date).len()), (None, Some(points), 3));
        assert!(Run::daily(day(1), &log).is_some());
    }

    #[test]
    fn calibration_compares_what_was_said_with_what_happened() {
        let mut log = GamesState::default();
        // 80% sure ten times, right seven times; 95% sure five times, always right; 50% sure twice, once right.
        for i in 0..10 {
            log.add(round(day(-i), GameId::Flaw, Some(80), i < 7, 0, false));
        }
        assert_eq!(Card::of(&log, day(0)).calibration, Some(90));
        for i in 0..5 {
            log.add(round(day(-i), GameId::Dial, Some(95), true, 0, false));
        }
        log.add(round(day(0), GameId::Dial, Some(50), true, 0, false));
        log.add(round(day(0), GameId::Dial, Some(50), false, 0, false));
        log.add(round(day(0), GameId::Digits, None, false, 0, false));
        let said = log.said(None, day(0));
        assert_eq!(said, [Tally { n: 2, right: 1 }, Tally { n: 10, right: 7 }, Tally { n: 5, right: 5 }]);
        assert_eq!(said.map(Tally::percent), [None, Some(70), Some(100)]);
        assert_eq!(log.said(Some(GameId::Flaw), day(0)), [Tally::default(), Tally { n: 10, right: 7 }, Tally::default()]);
        // The gap: 10 points over ten rounds, 5 over five, 0 over two.
        assert_eq!(calibration(said), Some(93));
        // Nine staked rounds say nothing yet, nor do ones older than four weeks.
        assert_eq!(Card::of(&log, day(-20)).calibration, None);
        assert_eq!(Card::of(&log, day(28)).calibration, None);
        let trend = Card::of(&log, day(7)).trend;
        assert_eq!((trend[WEEKS - 1], trend[WEEKS - 2], trend[0]), (Some(93.0), Some(93.0), None));
    }

    #[test]
    fn weeks_average_the_points_of_a_round() {
        let mut log = GamesState::default();
        for (n, game, points) in [(0, GameId::Flaw, 60), (-6, GameId::Dial, 20), (-7, GameId::Flaw, -50), (-55, GameId::Flaw, 10), (-56, GameId::Flaw, 99)] {
            log.add(round(day(n), game, Some(80), points > 0, points, false));
        }
        let all = log.weekly(None, day(0));
        assert_eq!((all[7], all[6], all[5], all[0]), (Some(40.0), Some(-50.0), None, Some(10.0)));
        assert_eq!(log.weekly(Some(GameId::Flaw), day(0))[7], Some(60.0));
        assert_eq!(log.right(GameId::Flaw, day(0)), Tally { n: 4, right: 3 });
    }
}
