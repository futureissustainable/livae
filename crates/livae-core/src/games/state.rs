//! What was finished, by day: `games-state.json` next to the settings. The journal file never hears of the games
//! (it stays Vesper's format); the picker reads today's results from here.
//!
//! ```json
//! { "days": { "2026-12-01": { "digits": "Exact · 4 steps", "lexis": "3/6" } } }
//! ```

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use super::GameId;

/// The file's name inside the app's data folder.
pub const FILE: &str = "games-state.json";
/// Days kept: enough for a year's look back, small enough to read on every open.
const KEEP_DAYS: i64 = 400;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GamesState {
    /// Day ("2026-12-01") to game id to its short result.
    pub days: BTreeMap<String, BTreeMap<String, String>>,
}

fn key(date: NaiveDate) -> String {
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
        let text = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        crate::write_atomic(path, format!("{text}\n").as_bytes())
    }

    pub fn result(&self, date: NaiveDate, game: GameId) -> Option<&str> {
        self.days.get(&key(date)).and_then(|d| d.get(game.id())).map(String::as_str)
    }

    /// Every game finished on `date`, in the picker's order.
    pub fn results(&self, date: NaiveDate) -> Vec<(GameId, String)> {
        GameId::ALL.into_iter().filter_map(|g| self.result(date, g).map(|r| (g, r.to_string()))).collect()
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

    /// Drop days more than `KEEP_DAYS` before `today`, and names that are not dates.
    fn prune(&mut self, today: NaiveDate) {
        self.days.retain(|k, _| NaiveDate::parse_from_str(k, "%Y-%m-%d").is_ok_and(|d| (today - d).num_days() <= KEEP_DAYS));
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

/// The results of `date`, for the picker.
pub fn results(path: &Path, date: NaiveDate) -> Vec<(GameId, String)> {
    GamesState::load(path).results(date)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    #[test]
    fn results_are_kept_per_day_and_the_first_finish_counts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("data").join(FILE);
        assert!(results(&path, day(1)).is_empty());
        record(&path, day(1), GameId::Lexis, "3/6").unwrap();
        record(&path, day(1), GameId::Digits, "Exact · 4 steps").unwrap();
        record(&path, day(1), GameId::Lexis, "5/6").unwrap();
        record(&path, day(2), GameId::Dial, "264/300").unwrap();
        // The picker's order, whatever order they were played in.
        assert_eq!(results(&path, day(1)), vec![(GameId::Digits, "Exact · 4 steps".to_string()), (GameId::Lexis, "3/6".to_string())]);
        assert_eq!(results(&path, day(2)), vec![(GameId::Dial, "264/300".to_string())]);
        assert!(results(&path, day(3)).is_empty());
        // The file is plain JSON by day and game id, and no copy is left behind.
        let text = std::fs::read_to_string(&path).unwrap();
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(json["days"]["2026-12-01"]["lexis"], "3/6");
        assert_eq!(json["days"]["2026-12-02"]["dial"], "264/300");
        let names: Vec<String> = std::fs::read_dir(path.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().to_string()).collect();
        assert_eq!(names, [FILE]);
    }

    #[test]
    fn a_damaged_file_starts_again_and_old_days_go() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(GamesState::load(&path), GamesState::default());
        record(&path, day(1), GameId::Trivia, "3/3").unwrap();
        assert_eq!(results(&path, day(1)), vec![(GameId::Trivia, "3/3".to_string())]);

        let mut s = GamesState::default();
        s.set(NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(), GameId::Pulse, "6/7");
        s.set(day(1), GameId::Pulse, "7/7");
        s.days.insert("someday".into(), BTreeMap::new());
        s.save(&path).unwrap();
        record(&path, day(2), GameId::Verdict, "4/5").unwrap();
        let kept: Vec<String> = GamesState::load(&path).days.keys().cloned().collect();
        assert_eq!(kept, ["2026-12-01", "2026-12-02"]);
        // Unknown fields from a newer build are ignored, missing ones are empty.
        std::fs::write(&path, "\u{feff}{\"version\":2}").unwrap();
        assert_eq!(GamesState::load(&path), GamesState::default());
    }
}
