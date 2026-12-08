//! What was played: `games-state.json` next to the settings. The journal file never hears of the games (it stays
//! Vesper's format). Every answered round of a drill is kept as it is answered, so a half-played Daily Sharp goes on
//! where it stopped and `sharp` can work out scores and calibration from one list; a game of the archive keeps its
//! day's short result.
//!
//! ```json
//! { "days": { "2026-12-01": { "lexis": "3/6" } },
//!   "rounds": [{ "day": "2026-12-04", "game": "flaw", "q": "9f1c02ab", "sure": 80, "ok": true, "points": 60, "daily": true }] }
//! ```

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::GameId;

/// The file's name inside the app's data folder.
pub const FILE: &str = "games-state.json";
/// A day's entry for how the evening's drill ended ("played" or "skipped"): no game has this id.
const EVENING: &str = "evening";
/// Days kept: enough for a year's look back, small enough to read on every open.
const KEEP_DAYS: i64 = 400;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GamesState {
    /// Day ("2026-12-01") to game id to its short result.
    pub days: BTreeMap<String, BTreeMap<String, String>>,
    /// Every answered round of the drills, oldest first.
    pub rounds: Vec<Round>,
}

/// One answered round of a drill.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Round {
    /// "2026-12-04".
    pub day: String,
    /// The drill's id ("flaw").
    pub game: String,
    /// Which question it was, so practice deals the ones not seen for longest.
    pub q: String,
    /// The confidence that was staked, in percent (Flaw and Dial).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sure: Option<u8>,
    pub ok: bool,
    pub points: i32,
    /// Part of the day's Daily Sharp, not practice.
    pub daily: bool,
}

pub(super) fn key(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

impl GamesState {
    /// The saved state; a missing or unreadable file reads as nothing finished.
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()).unwrap_or_default()
    }

    /// Written to a copy that is then swapped in, so a crash never leaves half a file.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string(self).map_err(io::Error::other)?;
        crate::write_atomic(path, format!("{text}\n").as_bytes())
    }

    pub fn result(&self, date: NaiveDate, game: GameId) -> Option<&str> {
        self.days.get(&key(date)).and_then(|d| d.get(game.id())).map(String::as_str)
    }

    /// The day's first finish counts, as in any daily puzzle: playing again does not change it. True when stored.
    pub fn set(&mut self, date: NaiveDate, game: GameId, result: &str) -> bool {
        let day = self.days.entry(key(date)).or_default();
        if day.contains_key(game.id()) {
            return false;
        }
        day.insert(game.id().to_string(), result.to_string());
        true
    }

    /// How the evening's drill of `date` ended: "played" or "skipped"; None until it has.
    pub fn evening(&self, date: NaiveDate) -> Option<&str> {
        self.days.get(&key(date)).and_then(|d| d.get(EVENING)).map(String::as_str)
    }

    /// The first ending counts. True when stored.
    pub fn set_evening(&mut self, date: NaiveDate, played: bool) -> bool {
        let day = self.days.entry(key(date)).or_default();
        if day.contains_key(EVENING) {
            return false;
        }
        day.insert(EVENING.to_string(), if played { "played" } else { "skipped" }.to_string());
        true
    }

    /// Drop days more than `KEEP_DAYS` before `today`, and names that are not dates.
    fn prune(&mut self, today: NaiveDate) {
        let keep = |day: &str| NaiveDate::parse_from_str(day, "%Y-%m-%d").is_ok_and(|d| (today - d).num_days() <= KEEP_DAYS);
        self.days.retain(|day, _| keep(day));
        self.rounds.retain(|r| keep(&r.day));
    }

    /// Add an answered round. A day's Daily Sharp holds one round of a drill, and the first one counts. True when
    /// stored.
    pub fn add(&mut self, round: Round) -> bool {
        if round.daily && self.rounds.iter().any(|r| r.daily && r.day == round.day && r.game == round.game) {
            return false;
        }
        self.rounds.push(round);
        true
    }
}

/// Record that `game` was finished on `date` with `result`: read, add, write. An unreadable file is started again
/// (it only ever held scores).
pub fn record(path: &Path, date: NaiveDate, game: GameId, result: &str) -> io::Result<()> {
    let mut state = GamesState::load(path);
    if state.set(date, game, result) {
        state.prune(date);
        state.save(path)?;
    }
    Ok(())
}

/// Record an answered round, the same way.
pub fn record_round(path: &Path, date: NaiveDate, round: Round) -> io::Result<()> {
    let mut state = GamesState::load(path);
    if state.add(round) {
        state.prune(date);
        state.save(path)?;
    }
    Ok(())
}

/// Record how the evening's drill of `date` ended (played to the end, or skipped), the same way.
pub fn record_evening(path: &Path, date: NaiveDate, played: bool) -> io::Result<()> {
    let mut state = GamesState::load(path);
    if state.set_evening(date, played) {
        state.prune(date);
        state.save(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    fn result(path: &Path, date: NaiveDate, game: GameId) -> Option<String> {
        GamesState::load(path).result(date, game).map(str::to_string)
    }

    fn round(day: &str, game: &str, points: i32, daily: bool) -> Round {
        Round { day: day.into(), game: game.into(), q: "a".into(), sure: Some(80), ok: points > 0, points, daily }
    }

    #[test]
    fn results_and_rounds_are_kept_and_the_first_finish_counts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data").join(FILE);
        record(&path, day(1), GameId::Lexis, "3/6").unwrap();
        record(&path, day(1), GameId::Lexis, "5/6").unwrap();
        record(&path, day(2), GameId::Trivia, "2/3").unwrap();
        assert_eq!((result(&path, day(1), GameId::Lexis).as_deref(), result(&path, day(1), GameId::Trivia)), (Some("3/6"), None));
        // The day's own round of a drill is kept once; practice adds up.
        for points in [60, -50] {
            record_round(&path, day(2), round("2026-12-02", "flaw", points, true)).unwrap();
            record_round(&path, day(2), round("2026-12-02", "flaw", points, false)).unwrap();
        }
        let kept = GamesState::load(&path);
        assert_eq!(kept.rounds.iter().map(|r| (r.points, r.daily)).collect::<Vec<_>>(), [(60, true), (60, false), (-50, false)]);
        assert_eq!(result(&path, day(2), GameId::Trivia).as_deref(), Some("2/3"), "rounds and results share the file");
        // No copy is left behind.
        let names: Vec<String> = std::fs::read_dir(path.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect();
        assert_eq!(names, [FILE]);
        // How the evening's drill ended sits beside the results; the first ending counts.
        assert_eq!(GamesState::load(&path).evening(day(2)), None);
        record_evening(&path, day(2), false).unwrap();
        record_evening(&path, day(2), true).unwrap();
        let kept = GamesState::load(&path);
        assert_eq!((kept.evening(day(2)), kept.evening(day(1))), (Some("skipped"), None));
        assert_eq!(kept.result(day(2), GameId::Trivia), Some("2/3"));
    }

    #[test]
    fn older_files_read_on_damaged_ones_start_again_and_old_days_go() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(GamesState::load(&path), GamesState::default());
        // A file from before the drills: its results stay, its rounds are empty. Unknown fields are ignored.
        std::fs::write(&path, "\u{feff}{\"version\":2,\"days\":{\"2026-12-01\":{\"lexis\":\"3/6\",\"digits\":\"Exact\"}}}").unwrap();
        record_round(&path, day(2), round("2026-12-02", "dial", 40, true)).unwrap();
        assert_eq!(result(&path, day(1), GameId::Lexis).as_deref(), Some("3/6"));

        let mut s = GamesState::default();
        s.set(NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(), GameId::Pulse, "6/7");
        s.set(day(1), GameId::Pulse, "7/7");
        s.days.insert("someday".into(), BTreeMap::new());
        s.add(round("2025-01-01", "flaw", 60, true));
        s.add(round("2026-12-01", "flaw", 70, true));
        s.save(&path).unwrap();
        record(&path, day(2), GameId::Trivia, "3/3").unwrap();
        let s = GamesState::load(&path);
        assert_eq!(s.days.keys().collect::<Vec<_>>(), ["2026-12-01", "2026-12-02"]);
        assert_eq!(s.rounds.iter().map(|r| r.points).collect::<Vec<_>>(), [70]);
    }
}
