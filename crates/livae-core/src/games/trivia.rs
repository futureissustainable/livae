//! Trivia: three questions a day about things worth knowing (history, science, technology, economics), four
//! answers each, and one line on why the right one matters.

use chrono::NaiveDate;

use super::packs::trivia::QUESTIONS;
use super::{rotation, Rng, Topic};

pub const ROUNDS: usize = 3;
pub const OPTIONS: usize = 4;

/// A question; the first option is the right one (the game shows them in the day's order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Question {
    pub topic: Topic,
    pub q: &'static str,
    pub options: [&'static str; OPTIONS],
    pub why: &'static str,
}

/// The three of `date`, each with the order its options are shown in (places in `options`).
pub fn questions(date: NaiveDate) -> [(&'static Question, [usize; OPTIONS]); ROUNDS] {
    let i = rotation(date, "trivia", QUESTIONS.len(), ROUNDS);
    let mut rng = Rng::for_day(date, "trivia/options");
    [0, 1, 2].map(|k| {
        let mut order = [0, 1, 2, 3];
        rng.shuffle(&mut order);
        (&QUESTIONS[i[k]], order)
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trivia {
    questions: [(&'static Question, [usize; OPTIONS]); ROUNDS],
    round: usize,
    /// The row pressed this round.
    picked: Option<usize>,
    results: Vec<bool>,
}

impl Trivia {
    pub fn new(date: NaiveDate) -> Self {
        Self::with(questions(date))
    }

    pub fn with(questions: [(&'static Question, [usize; OPTIONS]); ROUNDS]) -> Self {
        Self { questions, round: 0, picked: None, results: Vec::new() }
    }

    pub fn round(&self) -> usize {
        self.round
    }

    pub fn question(&self) -> &'static Question {
        self.questions[self.round].0
    }

    /// The answers row by row.
    pub fn options(&self) -> [&'static str; OPTIONS] {
        let (q, order) = self.questions[self.round];
        order.map(|i| q.options[i])
    }

    /// The row holding the right answer.
    pub fn correct(&self) -> usize {
        self.questions[self.round].1.iter().position(|i| *i == 0).unwrap_or(0)
    }

    pub fn picked(&self) -> Option<usize> {
        self.picked
    }

    pub fn results(&self) -> &[bool] {
        &self.results
    }

    pub fn score(&self) -> usize {
        self.results.iter().filter(|r| **r).count()
    }

    pub fn finished(&self) -> bool {
        self.picked.is_some() && self.round + 1 == ROUNDS
    }

    /// Press a row: whether it was right. None once this question is answered.
    pub fn pick(&mut self, row: usize) -> Option<bool> {
        if self.picked.is_some() || row >= OPTIONS {
            return None;
        }
        let right = row == self.correct();
        self.picked = Some(row);
        self.results.push(right);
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

    /// "3/3".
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
    fn the_pack_has_sixty_questions_each_asked_once() {
        assert!(QUESTIONS.len() >= 60, "{} questions", QUESTIONS.len());
        assert_eq!(QUESTIONS.iter().map(|q| q.q.to_lowercase()).collect::<HashSet<_>>().len(), QUESTIONS.len(), "a question is asked twice");
        assert_eq!(QUESTIONS.iter().map(|q| q.why).collect::<HashSet<_>>().len(), QUESTIONS.len(), "a reason is used twice");
        for q in QUESTIONS {
            // Two lines of the question style at most; answers that fit their row.
            assert!((12..=100).contains(&q.q.chars().count()) && q.q.ends_with('?'), "{}: {} characters", q.q, q.q.chars().count());
            assert_eq!(q.options.iter().map(|o| o.to_lowercase()).collect::<HashSet<_>>().len(), OPTIONS, "{}: an answer twice", q.q);
            assert!(q.options.iter().all(|o| (1..=44).contains(&o.chars().count())), "{}: {:?}", q.q, q.options);
            assert!((40..=150).contains(&q.why.chars().count()) && q.why.ends_with('.'), "{}: reason of {}", q.q, q.why.chars().count());
            assert!(!q.q.contains('\u{2014}') && !q.why.contains('\u{2014}'));
        }
        // Useful knowledge across the four fields, none of them thin.
        let of = |topics: &[Topic]| QUESTIONS.iter().filter(|q| topics.contains(&q.topic)).count();
        assert!(of(&[Topic::History, Topic::World]) >= 10, "history");
        assert!(of(&[Topic::Science, Topic::Physics, Topic::Medicine, Topic::Space]) >= 12, "science");
        assert!(of(&[Topic::Technology, Topic::Energy, Topic::Industry, Topic::Transport]) >= 12, "technology");
        assert!(of(&[Topic::Economy]) >= 12, "economics");
    }

    #[test]
    fn twenty_days_use_every_question_once_and_the_right_answer_moves() {
        let mut seen = HashSet::new();
        let mut rows = [0usize; OPTIONS];
        for n in 0..(QUESTIONS.len() / ROUNDS) as i64 {
            let three = questions(day(n));
            assert_eq!(three, questions(day(n)));
            for (q, order) in three {
                assert!(seen.insert(q.q), "day {n} repeats a question");
                let mut sorted = order;
                sorted.sort_unstable();
                assert_eq!(sorted, [0, 1, 2, 3]);
                rows[order.iter().position(|i| *i == 0).unwrap()] += 1;
            }
        }
        assert!(rows.iter().all(|n| *n >= 5), "the right answer sits on every row: {rows:?}");
    }

    #[test]
    fn three_questions_score_right_and_wrong() {
        let q: &'static Question = &QUESTIONS[0];
        let mut g = Trivia::with([(q, [2, 0, 3, 1]), (q, [0, 1, 2, 3]), (q, [3, 2, 1, 0])]);
        assert_eq!((g.correct(), g.options()[1], g.picked()), (1, q.options[0], None));
        assert!(!g.next_round(), "answer first");
        assert_eq!((g.pick(4), g.pick(1), g.pick(0)), (None, Some(true), None));
        assert!(g.next_round());
        assert_eq!((g.round(), g.correct()), (1, 0));
        assert_eq!(g.pick(3), Some(false));
        assert_eq!(g.result(), None);
        g.next_round();
        assert_eq!(g.correct(), 3);
        assert_eq!(g.pick(3), Some(true));
        assert!(g.finished() && !g.next_round());
        assert_eq!((g.score(), g.results()), (2, &[true, false, true][..]));
        assert_eq!(g.result().as_deref(), Some("2/3"));
    }
}
