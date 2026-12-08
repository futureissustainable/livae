//! The evening journal's one screen (Mateus, 07.12.2026; design 03 with 02's open writing area,
//! `work/Agents/WIP/Design/livae-journal-simplification 07.12.2026/`), laid out once for both apps as the games are:
//! the date, the day's five words, each habit with a check and a cross, the open note over one hairline that fills
//! to the 90-character floor, and More, the dismiss text and Save in the footer. The note's text itself is the
//! system's own text field, placed on `Laid::note`; everything else is this scene.

use chrono::NaiveDate;

use super::*;
use crate::journal::{Draft, DAY_LABELS, MIN_CHARS};
use crate::settings::Habit;

/// The panel's width; its height follows the habits.
pub const W: f32 = 600.0;
pub const SIDE: f32 = 32.0;
pub const INNER: f32 = W - 2.0 * SIDE;
const TOP: f32 = 28.0;
const DATE_H: f32 = 20.0;
const RATING_Y: f32 = TOP + DATE_H + 16.0;
/// The day's five words, in whole points so the chosen chip's edge stays sharp.
const CHIP_H: f32 = 32.0;
const CHIP_GAP: f32 = 4.0;
const CHIP_W: f32 = (INNER - 4.0 * CHIP_GAP) / 5.0;
/// A habit: its name, then the check and the cross, 28 pt circles 4 apart; a press counts on the whole 32 pt square
/// around each.
const HABIT_H: f32 = 32.0;
const MARK: f32 = 28.0;
const MARK_GAP: f32 = 4.0;
/// From a habit's name to the right edge of its cross.
const MARKS_W: f32 = 8.0 + 2.0 * MARK + MARK_GAP;
const HABIT_GAP: f32 = 24.0;
const LINE_GAP: f32 = 4.0;
/// The note: 20 pt text on 30 pt lines, five of them.
pub const NOTE_SIZE: f32 = 20.0;
pub const NOTE_LINE: f32 = 30.0;
const NOTE_H: f32 = 5.0 * NOTE_LINE;
const ERROR_H: f32 = 20.0;
const FOOTER_H: f32 = 40.0;
/// Left and right of a footer button's text.
const PILL_PAD: f32 = 12.0;
const SAVE_W: f32 = 96.0;
const BOTTOM: f32 = 24.0;
pub const ERROR_TEXT: &str = "Could not save. Check the file and retry.";
pub const PLACEHOLDER: &str = "What did today teach you?";

/// What a press on the note's face does (`Action::Note`); the dismiss text is `Action::Dismiss`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// One of the day's five words.
    Day(usize),
    /// A habit's check or cross.
    Yes(usize),
    No(usize),
    /// A habit's name: unanswered, Yes, No, Yes.
    Habit(usize),
    /// Year view, Edit habits, the drills.
    More,
    Save,
}

impl Press {
    /// A press on the day or a habit, written into `draft`. False for More and Save (the app's own) and for a habit
    /// the settings no longer have.
    pub fn apply(self, draft: &mut Draft, habits: &[Habit]) -> bool {
        match self {
            Press::Day(i) if i < DAY_LABELS.len() => draft.day = Some(i),
            Press::Yes(i) | Press::No(i) | Press::Habit(i) => {
                let Some(h) = habits.get(i) else { return false };
                match self {
                    Press::Habit(_) => draft.toggle(&h.key),
                    _ => draft.set(&h.key, matches!(self, Press::Yes(_))),
                }
            }
            _ => return false,
        }
        true
    }
}

/// What the face shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Face {
    pub date: Option<NaiveDate>,
    pub day: Option<usize>,
    /// Each habit's name and answer, in the settings' order.
    pub habits: Vec<(String, Option<bool>)>,
    /// The note's length as Save counts it.
    pub chars: usize,
    pub complete: bool,
    pub saving: bool,
    /// The last Save failed.
    pub error: bool,
    /// "Snooze 15 min", "Close", "Cancel".
    pub dismiss: String,
    /// Under the pointer, and where the keyboard is.
    pub hover: Option<Action>,
    pub focus: Option<Action>,
}

/// The face, and where the note's own text field goes (x, y, w, h).
pub struct Laid {
    pub scene: Scene,
    pub note: (f32, f32, f32, f32),
}

/// Each habit's place: its line, x, and the width of its name.
fn habit_places(habits: &[(String, Option<bool>)]) -> Vec<(usize, f32, f32)> {
    let mut out = Vec::new();
    let (mut x, mut line) = (0.0f32, 0usize);
    for (name, _) in habits {
        let name_w = LABEL.width(name).ceil().min(INNER - MARKS_W);
        let w = name_w + MARKS_W;
        if x > 0.0 && x + w > INNER {
            line += 1;
            x = 0.0;
        }
        out.push((line, x, name_w));
        x += w + HABIT_GAP;
    }
    out
}

impl Face {
    /// What `draft` holds for `date`, with `note` in the text field: the day, each of `habits` with its answer, and
    /// whether Save has all it needs. The app adds what only it knows (saving, the error, the pointer, the keyboard).
    pub fn of(draft: &Draft, habits: &[Habit], note: String, date: NaiveDate) -> Self {
        let entry = draft.entry(note);
        let keys: Vec<&str> = habits.iter().map(|h| h.key.as_str()).collect();
        Self {
            date: Some(date),
            day: draft.day,
            habits: habits.iter().map(|h| (h.label.clone(), draft.answer(&h.key))).collect(),
            chars: entry.note_len(),
            complete: entry.is_complete(&keys),
            ..Self::default()
        }
    }

    fn hot(&self, a: Action) -> bool {
        self.hover == Some(a)
    }

    #[allow(clippy::too_many_arguments)] // a box, a radius
    fn ring(&self, s: &mut Scene, a: Action, x: f32, y: f32, w: f32, h: f32, radius: f32) {
        if self.focus == Some(a) {
            s.ring(x, y, w, h, radius);
        }
    }

    pub fn lay(&self) -> Laid {
        let mut s = Scene::new(W, 0.0);
        let label = self.date.map(crate::journal::date_label).unwrap_or_default();
        s.text(label, SIDE, TOP, INNER, DATE_H, LABEL, SECONDARY, Align::Left);

        // The day's five words: the chosen one a chip tinted in its colour (the word itself stays in the text colour,
        // which every tint carries), the others quiet.
        for (i, word) in DAY_LABELS.iter().enumerate() {
            let x = SIDE + i as f32 * (CHIP_W + CHIP_GAP);
            let a = Action::Note(Press::Day(i));
            let ink = if self.day == Some(i) {
                s.fill(x, RATING_Y, CHIP_W, CHIP_H, CHIP_H / 2.0, Color::day(i).alpha(0.2));
                s.stroke(x, RATING_Y, CHIP_W, CHIP_H, CHIP_H / 2.0, 1.0, Color::day(i).alpha(0.48));
                TEXT
            } else if self.hot(a) {
                s.fill(x, RATING_Y, CHIP_W, CHIP_H, CHIP_H / 2.0, SURFACE);
                TEXT
            } else {
                SECONDARY
            };
            s.text(*word, x, RATING_Y, CHIP_W, CHIP_H, BUTTON, ink, Align::Center);
            self.ring(&mut s, a, x, RATING_Y, CHIP_W, CHIP_H, CHIP_H / 2.0);
            s.hit(x, RATING_Y, CHIP_W, CHIP_H, a);
        }

        let habits_y = RATING_Y + CHIP_H + 20.0;
        let places = habit_places(&self.habits);
        let lines = places.last().map_or(0, |p| p.0 + 1);
        for (i, ((name, answer), (line, dx, name_w))) in self.habits.iter().zip(places).enumerate() {
            let (x, y) = (SIDE + dx, habits_y + line as f32 * (HABIT_H + LINE_GAP));
            let whole = Action::Note(Press::Habit(i));
            // The name's box reaches a little into the gap: a system that sets the name a hair wider must not cut it.
            let ink = if answer.is_some() || self.hot(whole) { TEXT } else { SECONDARY };
            s.text(name.clone(), x, y, name_w + 4.0, HABIT_H, LABEL, ink, Align::Left);
            s.hit(x, y, name_w + 8.0 - MARK_GAP / 2.0, HABIT_H, whole);
            for (k, (icon, value)) in [(Icon::Check, true), (Icon::X, false)].into_iter().enumerate() {
                let mx = x + name_w + 8.0 + k as f32 * (MARK + MARK_GAP);
                let my = y + (HABIT_H - MARK) / 2.0;
                let a = Action::Note(if value { Press::Yes(i) } else { Press::No(i) });
                let chosen = *answer == Some(value);
                if chosen || self.hot(a) {
                    s.fill(mx, my, MARK, MARK, MARK / 2.0, if chosen { SURFACE_STRONG } else { SURFACE });
                }
                s.icon(icon, mx + 6.0, my + 6.0, 16.0, if chosen || self.hot(a) { TEXT } else { TERTIARY });
                s.hit(mx - MARK_GAP / 2.0, y, MARK + MARK_GAP, HABIT_H, a);
            }
            self.ring(&mut s, whole, x - 6.0, y, 6.0 + name_w + MARKS_W + MARK_GAP / 2.0, HABIT_H, R_MENU);
        }

        let note_y = if lines == 0 { habits_y } else { habits_y + lines as f32 * HABIT_H + (lines - 1) as f32 * LINE_GAP + 24.0 };
        let note = (SIDE, note_y, INNER, NOTE_H);

        // The note's floor as one hairline: it fills from the left as the note grows and is full at 90.
        let meter_y = note_y + NOTE_H + 12.0;
        let share = (self.chars as f32 / MIN_CHARS as f32).min(1.0);
        s.fill(SIDE, meter_y, INNER, 1.0, 0.0, Color::white(0.10));
        if share > 0.0 {
            s.fill(SIDE, meter_y, (INNER * share).round(), 1.0, 0.0, if share >= 1.0 { TEXT } else { Color::white(0.55) });
        }

        // The footer, 20 under the hairline; a failed save says so in between, nearer the Save it belongs to.
        let mut y = meter_y + 1.0 + 20.0;
        if self.error {
            let top = meter_y + 1.0 + 12.0;
            let w = LABEL.width(ERROR_TEXT).ceil() + 1.0;
            s.icon(Icon::TriangleAlert, W - SIDE - w - 24.0, top + 2.0, 16.0, Color::rgb(tokens::color::status::ERROR));
            s.text(ERROR_TEXT, W - SIDE - w, top, w, ERROR_H, LABEL, TEXT, Align::Right);
            y = top + ERROR_H + 8.0;
        }

        // More on the left; the dismiss text and Save on the right.
        let more = Action::Note(Press::More);
        let more_x = SIDE - PILL_PAD;
        let more_w = PILL_PAD + 16.0 + 8.0 + LABEL.width("More").ceil() + PILL_PAD;
        if self.hot(more) {
            s.fill(more_x, y, more_w, FOOTER_H, FOOTER_H / 2.0, SURFACE);
        }
        let ink = if self.hot(more) { TEXT } else { SECONDARY };
        s.icon(Icon::SlidersVertical, SIDE, y + (FOOTER_H - 16.0) / 2.0, 16.0, ink);
        s.text("More", SIDE + 24.0, y, more_w - 24.0 - PILL_PAD, FOOTER_H, LABEL, ink, Align::Left);
        self.ring(&mut s, more, more_x, y, more_w, FOOTER_H, FOOTER_H / 2.0);
        s.hit(more_x, y, more_w, FOOTER_H, more);

        // Save waits at 45% until the day is complete.
        let save = Action::Note(Press::Save);
        let save_x = W - SIDE - SAVE_W;
        let ready = self.complete || self.saving;
        s.fill(save_x, y, SAVE_W, FOOTER_H, FOOTER_H / 2.0, if ready { ACTION } else { ACTION.alpha(0.45) });
        s.text(if self.saving { "Saving\u{2026}" } else { "Save" }, save_x, y, SAVE_W, FOOTER_H, BUTTON, INK, Align::Center);
        self.ring(&mut s, save, save_x, y, SAVE_W, FOOTER_H, FOOTER_H / 2.0);
        s.hit(save_x, y, SAVE_W, FOOTER_H, save);

        let dismiss_w = BUTTON.width(&self.dismiss).ceil() + 2.0 * PILL_PAD;
        let dismiss_x = save_x - 8.0 - dismiss_w;
        if self.hot(Action::Dismiss) {
            s.fill(dismiss_x, y, dismiss_w, FOOTER_H, FOOTER_H / 2.0, SURFACE);
        }
        s.text(self.dismiss.clone(), dismiss_x, y, dismiss_w, FOOTER_H, BUTTON, if self.hot(Action::Dismiss) { TEXT } else { SECONDARY }, Align::Center);
        self.ring(&mut s, Action::Dismiss, dismiss_x, y, dismiss_w, FOOTER_H, FOOTER_H / 2.0);
        s.hit(dismiss_x, y, dismiss_w, FOOTER_H, Action::Dismiss);

        s.h = y + FOOTER_H + BOTTOM;
        Laid { scene: s, note }
    }
}

/// The keyboard's stops, top down: the day (its chosen word, or the first; the arrows move along it), each habit, the
/// note (`None`), More, the dismiss text, Save.
pub fn stops(day: Option<usize>, habits: usize) -> Vec<Option<Action>> {
    let mut v = vec![Some(Action::Note(Press::Day(day.unwrap_or(0))))];
    v.extend((0..habits).map(|i| Some(Action::Note(Press::Habit(i)))));
    v.push(None);
    v.extend([Some(Action::Note(Press::More)), Some(Action::Dismiss), Some(Action::Note(Press::Save))]);
    v
}

/// Tab from `at` (None: the note), forwards or back.
pub fn tab(at: Option<Action>, day: Option<usize>, habits: usize, back: bool) -> Option<Action> {
    let stops = stops(day, habits);
    let here = match at {
        Some(Action::Note(Press::Day(_))) => 0,
        Some(Action::Note(Press::Yes(i) | Press::No(i))) => 1 + i,
        at => stops.iter().position(|s| *s == at).unwrap_or(1 + habits),
    };
    let n = stops.len();
    stops[if back { (here + n - 1) % n } else { (here + 1) % n }]
}

/// Left (`by` < 0) or Right with the keyboard on `at`: the press it makes. Along the day's words (the keyboard goes
/// with the word), or Yes and No on a habit.
pub fn arrow(at: Option<Action>, by: isize) -> Option<Action> {
    Some(Action::Note(match at? {
        Action::Note(Press::Day(i)) => Press::Day((i as isize + by).clamp(0, DAY_LABELS.len() as isize - 1) as usize),
        Action::Note(Press::Habit(i)) if by < 0 => Press::Yes(i),
        Action::Note(Press::Habit(i)) => Press::No(i),
        _ => return None,
    }))
}
