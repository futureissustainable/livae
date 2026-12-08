//! The evening popup, one thing at a time (Mateus, 07.12.2026): the journal or today's drill, never both on one
//! screen. `EveningFlow` (Settings) puts them in order and `DrillPool` deals the drill; both apps ask here what opens
//! first, what follows Save and what follows the drill, so the Mac and the PC walk the same evening.

use chrono::NaiveDate;

use crate::games::state::GamesState;
use crate::games::view::{Exits, Place};
use crate::games::{rotation, GameId};
use crate::settings::{DrillMode, DrillPool, EveningFlow};

/// What the popup shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Journal,
    Drill(Place),
}

/// Why a drill is on screen: as a step of the evening, or opened from More.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Flow,
    Browse,
}

impl Role {
    /// The drill's ways out. As a step, Skip and the way on move the evening on (the journal follows only in "drill,
    /// then journal"). From More, both ways lead back to the note, and `dismiss` is the note's own button.
    pub fn exits(self, flow: EveningFlow, dismiss: String) -> Exits {
        match self {
            Role::Flow => Exits { dismiss: "Skip".into(), done: if flow.after_drill().is_some() { "Continue" } else { "Done" }.into(), skip: None },
            Role::Browse => Exits { dismiss, done: "Back to note".into(), skip: Some("Back to note".into()) },
        }
    }
}

/// Every drill the pool can hold, in Settings' order: the day's three rounds, the four judgment drills, the older
/// games.
pub const DRILLS: [Place; 10] = [
    Place::Sharp,
    Place::Game(GameId::Flaw),
    Place::Game(GameId::Dial),
    Place::Game(GameId::Verdict),
    Place::Game(GameId::Digits),
    Place::Game(GameId::Groups),
    Place::Game(GameId::Lexis),
    Place::Game(GameId::Pulse),
    Place::Game(GameId::Chrono),
    Place::Game(GameId::Trivia),
];

/// A drill's name in Settings and menus.
pub fn title(place: Place) -> &'static str {
    match place {
        Place::Sharp => "Daily Sharp",
        Place::Drills => "All drills",
        Place::Game(g) => g.title(),
    }
}

/// An id from the settings as a drill; "drills" (the list) and unknown ids are none.
fn drill(id: &str) -> Option<Place> {
    Place::from_id(id).filter(|p| *p != Place::Drills)
}

impl DrillPool {
    /// The drills in the pool, in Settings' order, each once.
    pub fn places(&self) -> Vec<Place> {
        DRILLS.into_iter().filter(|p| self.contains(*p)).collect()
    }

    pub fn contains(&self, place: Place) -> bool {
        self.pool.iter().any(|id| drill(id) == Some(place))
    }

    /// A tick in Settings: in the pool, or out of it.
    pub fn toggle(&mut self, place: Place) {
        if self.contains(place) {
            self.pool.retain(|id| drill(id) != Some(place));
        } else {
            self.pool.push(place.id().to_string());
        }
    }

    /// The drill `date` deals. `Pick` always deals its drill; `Random` one of the pool, dealt from the date alone
    /// (the same on the Mac and the PC) and none twice before the whole pool has come. An empty pool, or a pick
    /// that names no drill, deals Daily Sharp.
    pub fn today(&self, date: NaiveDate) -> Place {
        if self.mode == DrillMode::Pick {
            return drill(&self.pick).unwrap_or(Place::Sharp);
        }
        let pool = self.places();
        rotation(date, "evening", pool.len(), 1).first().map_or(Place::Sharp, |&i| pool[i])
    }
}

/// `place` is over for `date`: the evening's drill was played to its end or skipped, or it was played anyway
/// (Daily Sharp's three rounds, an older game's result).
pub fn drill_done(log: &GamesState, date: NaiveDate, place: Place) -> bool {
    log.evening(date).is_some()
        || match place {
            Place::Sharp => log.score(date).is_some(),
            Place::Game(g) if GameId::ARCHIVE.contains(&g) => log.result(date, g).is_some(),
            _ => false,
        }
}

impl EveningFlow {
    /// The journal is part of the evening: saving it is what ends the evening for the schedule. With the drill
    /// alone, the drill's end does.
    pub fn asks_journal(self) -> bool {
        self != EveningFlow::GameOnly
    }

    /// What the popup opens on.
    pub fn first(self, drill: Place, drill_done: bool) -> Step {
        match self {
            EveningFlow::JournalOnly | EveningFlow::JournalThenGame => Step::Journal,
            EveningFlow::GameThenJournal if drill_done => Step::Journal,
            EveningFlow::GameThenJournal | EveningFlow::GameOnly => Step::Drill(drill),
        }
    }

    /// After Save: today's drill when it follows and is not over yet; None closes the popup.
    pub fn after_journal(self, drill: Place, drill_done: bool) -> Option<Step> {
        (self == EveningFlow::JournalThenGame && !drill_done).then_some(Step::Drill(drill))
    }

    /// After the drill (played or skipped): the journal when it follows; None closes the popup.
    pub fn after_drill(self) -> Option<Step> {
        (self == EveningFlow::GameThenJournal).then_some(Step::Journal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::games::state::Round;

    fn day(n: i64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 7).unwrap() + chrono::TimeDelta::days(n)
    }

    #[test]
    fn each_flow_shows_one_thing_at_a_time_in_its_order() {
        use EveningFlow::*;
        let sharp = Place::Sharp;
        // Opening.
        assert_eq!(JournalOnly.first(sharp, false), Step::Journal);
        assert_eq!(JournalThenGame.first(sharp, false), Step::Journal);
        assert_eq!(GameThenJournal.first(sharp, false), Step::Drill(sharp));
        assert_eq!(GameThenJournal.first(sharp, true), Step::Journal, "a drill already over is not dealt again");
        assert_eq!(GameOnly.first(sharp, true), Step::Drill(sharp));
        // After Save.
        assert_eq!(JournalOnly.after_journal(sharp, false), None);
        assert_eq!(JournalThenGame.after_journal(sharp, false), Some(Step::Drill(sharp)));
        assert_eq!(JournalThenGame.after_journal(sharp, true), None);
        assert_eq!(GameThenJournal.after_journal(sharp, false), None);
        // After the drill.
        assert_eq!(GameThenJournal.after_drill(), Some(Step::Journal));
        assert!([JournalOnly, JournalThenGame, GameOnly].iter().all(|f| f.after_drill().is_none()));
        // What ends the evening for the schedule: the journal, unless the drill is all there is.
        assert!(!GameOnly.asks_journal() && [JournalOnly, JournalThenGame, GameThenJournal].iter().all(|f| f.asks_journal()));
        // A drill's ways out: as a step it can only be skipped or finished; from More it leads back to the note.
        assert_eq!(Role::Flow.exits(GameThenJournal, "Close".into()), Exits { dismiss: "Skip".into(), done: "Continue".into(), skip: None });
        assert_eq!(Role::Flow.exits(GameOnly, "Close".into()).done, "Done");
        assert_eq!(Role::Browse.exits(GameOnly, "Close".into()), Exits { dismiss: "Close".into(), done: "Back to note".into(), skip: Some("Back to note".into()) });
    }

    #[test]
    fn the_pool_deals_every_drill_before_any_repeats() {
        let pool = DrillPool::default();
        assert_eq!(pool.places(), DRILLS[..5]);
        let dealt: Vec<Place> = (0..5).map(|d| pool.today(day(d))).collect();
        let mut seen = dealt.clone();
        seen.sort_by_key(|p| p.id());
        seen.dedup();
        assert_eq!(seen.len(), 5, "{dealt:?}");
        // The same date deals the same drill everywhere.
        assert_eq!(pool.today(day(3)), DrillPool::default().today(day(3)));
        // Pick always deals its drill, from the pool or not; an empty pool or an unknown name deals Daily Sharp.
        let pick = DrillPool { mode: DrillMode::Pick, pick: "lexis".into(), ..DrillPool::default() };
        assert!((0..9).all(|d| pick.today(day(d)) == Place::Game(GameId::Lexis)));
        assert_eq!(DrillPool { mode: DrillMode::Pick, pick: "drills".into(), ..DrillPool::default() }.today(day(0)), Place::Sharp);
        assert_eq!(DrillPool { pool: vec!["chess".into(), "drills".into()], ..DrillPool::default() }.today(day(0)), Place::Sharp);
        // Ticks in Settings: unknown and repeated ids never deal twice; untick removes every copy.
        let mut p = DrillPool { pool: vec!["TRIVIA".into(), "trivia".into(), "chess".into()], ..DrillPool::default() };
        assert_eq!(p.places(), [Place::Game(GameId::Trivia)]);
        assert_eq!((0..4).map(|d| p.today(day(d))).collect::<Vec<_>>(), [Place::Game(GameId::Trivia); 4]);
        p.toggle(Place::Game(GameId::Trivia));
        p.toggle(Place::Sharp);
        assert_eq!((p.places(), p.pool.len()), (vec![Place::Sharp], 2));
        assert!(DRILLS.iter().all(|d| !title(*d).is_empty()));
    }

    #[test]
    fn a_drill_is_over_once_played_skipped_or_finished_anyway() {
        let mut log = GamesState::default();
        let lexis = Place::Game(GameId::Lexis);
        assert!(!drill_done(&log, day(0), Place::Sharp) && !drill_done(&log, day(0), lexis));
        log.set(day(0), GameId::Lexis, "3/6");
        assert!(drill_done(&log, day(0), lexis) && !drill_done(&log, day(0), Place::Sharp));
        for g in crate::games::sharp::today(day(0)) {
            log.add(Round { day: "2026-12-07".into(), game: g.id().into(), daily: true, ..Round::default() });
        }
        assert!(drill_done(&log, day(0), Place::Sharp));
        assert!(!drill_done(&log, day(1), Place::Game(GameId::Flaw)));
        log.set_evening(day(1), false);
        assert!(drill_done(&log, day(1), Place::Game(GameId::Flaw)));
    }
}
