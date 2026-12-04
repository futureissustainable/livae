//! Flaw: the sheet in a dark well, drawn by its kind. Every part of it can be picked; once answered the wrong part is
//! green, and a pick that missed is amber.

use super::run::{BODY_H, BODY_Y, Q_Y};
use super::*;
use crate::games::flaw::{Chart, Flaw, Item as Puzzle, Look, Sheet};

const HEAD_H: f32 = 36.0;
const NUMBER_W: f32 = 38.0;
pub(super) const TEXT_W: f32 = INNER - 32.0 - NUMBER_W;
/// The chart's bars stand between these, down from the sheet's top, and right of its axis.
const PLOT: (f32, f32, f32) = (70.0, 230.0, 68.0);

type Place4 = (f32, f32, f32, f32);

/// How a part looks now.
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    None,
    Hover,
    Picked,
    /// The flaw, once answered.
    Right,
    /// The pick, when it missed.
    Wrong,
    /// Everything else, once answered.
    Past,
}

/// Where each part lies, in the panel.
fn places(item: &Puzzle) -> Vec<Place4> {
    let (x, y) = (PAD, BODY_Y);
    match item.sheet {
        Sheet::Text { lines, .. } => {
            let heights: Vec<f32> = lines.iter().map(|(_, text)| metrics::lines(text, TEXT_W, LABEL.size, LABEL.weight) as f32 * LABEL.line).collect();
            // The rows share the room there is, up to a comfortable height.
            let space = ((BODY_H - HEAD_H - 10.0 - heights.iter().sum::<f32>()) / lines.len() as f32).clamp(8.0, 22.0).floor();
            let mut at = y + HEAD_H;
            heights
                .into_iter()
                .map(|h| {
                    at += h + space;
                    (x, at - h - space, INNER, h + space)
                })
                .collect()
        }
        Sheet::Table { rows, .. } => {
            let h = ((BODY_H - HEAD_H - 10.0) / rows.len() as f32).floor().min(42.0);
            (0..rows.len()).map(|i| (x, y + HEAD_H + i as f32 * h, INNER, h)).collect()
        }
        Sheet::Chart(c) => {
            let mut out = vec![(x + 12.0, y + 10.0, TITLE_IN.width(c.title).ceil() + 16.0, 30.0), (x + 6.0, y + PLOT.0 - 18.0, 58.0, PLOT.1 - PLOT.0 + 36.0)];
            for i in 0..c.bars.len() {
                let (bx, bw, top) = bar(&c, i);
                out.push((x + bx - 8.0, y + top - 28.0, bw + 16.0, PLOT.1 + 26.0 - (top - 28.0)));
            }
            out.push((x + 12.0, y + BODY_H - 36.0, LABEL.width(c.foot).ceil() + 16.0, 28.0));
            out
        }
        Sheet::Screen(parts) => parts.iter().map(|p| (x + p.at.0, y + p.at.1, p.at.2, p.at.3)).collect(),
    }
}

/// Bar `i`: its left edge, its width and its top, in the sheet.
fn bar(c: &Chart, i: usize) -> (f32, f32, f32) {
    let slot = (INNER - PLOT.2 - 16.0) / c.bars.len() as f32;
    let w = (slot * 0.5).min(92.0).round();
    ((PLOT.2 + slot * (i as f32 + 0.5) - w / 2.0).round(), w, (PLOT.1 - (PLOT.1 - PLOT.0) * c.bars[i].2).round())
}

const TITLE_IN: Style = Style::new(16.0, Weight::Medium, 24.0);

impl Session {
    pub(super) fn flaw(&self, s: &mut Scene, g: &Flaw) {
        let item = g.item();
        let answered = g.answer().is_some();
        s.text(item.q, PAD, Q_Y, INNER, 28.0, TITLE, TEXT, Align::Left);
        s.fill(PAD, BODY_Y, INNER, BODY_H, R_PANEL, Color::black(0.40));
        s.stroke(PAD, BODY_Y, INNER, BODY_H, R_PANEL, 1.0, Color::white(0.06));

        let places = places(item);
        let mark = |i: usize| match (answered, g.picked() == Some(i)) {
            (true, _) if i == item.flaw => Mark::Right,
            (true, true) => Mark::Wrong,
            (true, false) => Mark::Past,
            (false, true) => Mark::Picked,
            (false, false) if self.hot(Action::Part(i)) => Mark::Hover,
            _ => Mark::None,
        };
        match item.sheet {
            Sheet::Text { head, lines } => {
                self.sheet_head(s, head);
                for (i, (number, text)) in lines.iter().enumerate() {
                    let (x, y, _, h) = places[i];
                    let ink = row_mark(s, mark(i), places[i]);
                    let top = y + ((h - metrics::lines(text, TEXT_W, LABEL.size, LABEL.weight) as f32 * LABEL.line) / 2.0).round();
                    s.text(*number, x + 16.0, top, NUMBER_W, 20.0, LABEL.figures(), if ink == TEXT { TERTIARY } else { ink }, Align::Left);
                    s.paragraph(*text, x + 16.0 + NUMBER_W, top, TEXT_W, y + h - top, LABEL, ink, Align::Left);
                }
            }
            Sheet::Table { head, rows } => {
                self.sheet_head(s, head);
                for (i, row) in rows.iter().enumerate() {
                    let (x, y, w, h) = places[i];
                    if row.sum {
                        s.line(x + 16.0, y, x + w - 16.0, y, 1.0, Color::white(0.16));
                    }
                    let ink = row_mark(s, mark(i), places[i]);
                    let style = if row.sum { BODY_STRONG } else { BODY };
                    s.text(row.label, x + 16.0, y, 300.0, h, style, ink, Align::Left);
                    s.text(row.value, x + 316.0, y, w - 332.0, h, style.figures(), ink, Align::Right);
                }
            }
            Sheet::Chart(c) => self.chart(s, &c, &places, mark),
            Sheet::Screen(parts) => {
                for (i, p) in parts.iter().enumerate() {
                    let (x, y, w, h) = places[i];
                    let m = mark(i);
                    let ink = if m == Mark::Past { TERTIARY } else { TEXT };
                    let fade = if m == Mark::Past { 0.45 } else { 1.0 };
                    match p.look {
                        Look::Title => s.text(p.text, x, y, w, h, Style::new(18.0, Weight::Medium, 26.0), ink, Align::Left),
                        Look::Text => s.text(p.text, x, y, w, h, LABEL, ink.alpha(0.82), Align::Left),
                        Look::Label => s.text(p.text, x, y, w, h, LABEL, ink, Align::Left),
                        Look::Field => {
                            s.fill(x, y, w, h, R_CONTROL, Color::white(0.055));
                            s.stroke(x, y, w, h, R_CONTROL, 1.0, LINE_STRONG);
                            s.text(p.text, x + 12.0, y, w - 24.0, h, LABEL, ink.alpha(0.82), Align::Left);
                        }
                        Look::Action => {
                            s.fill(x, y, w, h, h / 2.0, ACTION.alpha(fade));
                            s.text(p.text, x, y, w, h, BUTTON, INK, Align::Center);
                        }
                        Look::Quiet => {
                            s.fill(x, y, w, h, h / 2.0, SURFACE);
                            s.text(p.text, x, y, w, h, BUTTON, ink, Align::Center);
                        }
                        Look::Check(on) => {
                            let by = y + (h - 16.0) / 2.0;
                            if on {
                                s.fill(x + 4.0, by, 16.0, 16.0, 4.0, ACTION.alpha(fade));
                                s.icon(Icon::Check, x + 6.0, by + 2.0, 12.0, INK);
                            } else {
                                s.stroke(x + 4.0, by, 16.0, 16.0, 4.0, 1.0, Color::white(0.4));
                            }
                            s.text(p.text, x + 30.0, y, w - 34.0, h, LABEL, ink, Align::Left);
                        }
                        Look::Line => {
                            let (name, figure) = p.text.split_once('|').unwrap_or((p.text, ""));
                            s.text(name, x, y, w * 0.62, h, LABEL, ink, Align::Left);
                            s.text(figure, x + w * 0.5, y, w * 0.5, h, LABEL.figures(), ink, Align::Right);
                        }
                    }
                    let round = if matches!(p.look, Look::Action | Look::Quiet) { h / 2.0 } else { R_CONTROL };
                    let pad = if matches!(p.look, Look::Action | Look::Quiet | Look::Field) { 3.0 } else { 6.0 };
                    outline(s, m, (x - pad, y - pad.min(3.0), w + 2.0 * pad, h + 2.0 * pad.min(3.0)), round + pad.min(3.0));
                }
            }
        }
        for (i, (x, y, w, h)) in places.into_iter().enumerate() {
            if self.keys && self.cursor == i && !answered && g.picked() != Some(i) {
                s.stroke(x, y, w, h, R_CONTROL, 1.0, Color::rgb(dark::FOCUS));
            }
            if !answered {
                // A label is lower than a comfortable target: its place reaches a little past it.
                let more = ((28.0 - h) / 2.0).max(0.0);
                s.hit(x, y - more, w, h + 2.0 * more, Action::Part(i));
            }
        }

        self.confidences(s, g.picked().is_some(), g.answer(), |l| crate::games::sharp::stake(l, 1.0));
        if answered {
            self.reveal(s, item.why.0, item.why.1);
        }
    }

    fn sheet_head(&self, s: &mut Scene, head: (&'static str, &'static str)) {
        s.text(head.0, PAD + 16.0, BODY_Y + 8.0, 280.0, 24.0, SMALL, TERTIARY, Align::Left);
        s.text(head.1, PAD + 240.0, BODY_Y + 8.0, INNER - 256.0, 24.0, SMALL, TERTIARY, Align::Right);
    }

    fn chart(&self, s: &mut Scene, c: &Chart, places: &[Place4], mark: impl Fn(usize) -> Mark) {
        let (x, y) = (PAD, BODY_Y);
        let ink = |i: usize| if mark(i) == Mark::Past { TERTIARY } else { TEXT };
        s.text(c.title, x + 20.0, y + 10.0, INNER - 40.0, 30.0, TITLE_IN, ink(0), Align::Left);
        let steps = c.axis.len() - 1;
        for (k, label) in c.axis.iter().enumerate() {
            let ly = (y + PLOT.1 - (PLOT.1 - PLOT.0) * k as f32 / steps as f32).round();
            s.line(x + PLOT.2, ly + 0.5, x + INNER - 16.0, ly + 0.5, 1.0, Color::white(if k == 0 { 0.22 } else { 0.07 }));
            s.text(*label, x + 6.0, ly - 9.0, 52.0, 18.0, SMALL.figures(), ink(1), Align::Right);
        }
        for (i, (name, figure, _)) in c.bars.iter().enumerate() {
            let (bx, bw, top) = bar(c, i);
            let h = PLOT.1 - top;
            let last = i + 1 == c.bars.len();
            let fade = if mark(i + 2) == Mark::Past { 0.45 } else { 1.0 };
            // Square at the foot: the round box is as high as the bar, its lower corners covered.
            let color = if last { Color::white(0.92 * fade) } else { Color::rgb([0x62, 0x63, 0x65]).alpha(fade) };
            s.fill(x + bx, y + top, bw, h, if fade == 1.0 { 4.0f32.min(h / 2.0) } else { 0.0 }, color);
            s.text(*figure, x + bx - 30.0, y + top - 24.0, bw + 60.0, 22.0, BODY_STRONG.figures(), ink(i + 2), Align::Center);
            s.text(*name, x + bx - 30.0, y + PLOT.1 + 5.0, bw + 60.0, 20.0, SMALL, ink(i + 2), Align::Center);
        }
        let last = places.len() - 1;
        s.text(c.foot, x + 20.0, y + BODY_H - 36.0, INNER - 40.0, 28.0, LABEL, if mark(last) == Mark::Past { TERTIARY } else { SECONDARY }, Align::Left);
        for (i, at) in places.iter().enumerate() {
            outline(s, mark(i), *at, R_CONTROL);
        }
    }

    pub(super) fn flaw_key(&mut self, key: Key) -> Option<Action> {
        let Game::Run(run) = &self.game else { return None };
        let crate::games::sharp::Drill::Flaw(g) = &run.drill else { return None };
        let (parts, picked) = (g.item().parts(), g.picked());
        match key {
            Key::Char(c @ '1'..='9') => Some(Action::Part(c as usize - '1' as usize)),
            Key::Down => Some(Action::Part(picked.map_or(0, |p| (p + 1).min(parts - 1)))),
            Key::Up => Some(Action::Part(picked.map_or(parts - 1, |p| p.saturating_sub(1)))),
            Key::Left | Key::Right => {
                self.step_sure(key == Key::Right);
                None
            }
            Key::Enter | Key::Space if picked.is_some() => Some(Action::Sure(self.sure)),
            _ => None,
        }
    }
}

/// A row of text or of a table in its state; returns the colour of its words.
fn row_mark(s: &mut Scene, mark: Mark, (x, y, w, h): Place4) -> Color {
    match mark {
        Mark::None => TEXT,
        Mark::Hover => {
            s.fill(x + 1.0, y, w - 2.0, h, 0.0, Color::white(0.045));
            TEXT
        }
        Mark::Picked => {
            s.items.push(Item::Lane { x, y, w, h });
            Color::white(1.0)
        }
        Mark::Right | Mark::Wrong => {
            let color = if mark == Mark::Right { GREEN } else { AMBER };
            s.fill(x + 1.0, y, w - 2.0, h, 0.0, if mark == Mark::Right { GREEN_FILL } else { AMBER_FILL });
            s.fill(x, y, 2.0, h, 0.0, color);
            Color::white(1.0)
        }
        Mark::Past => TERTIARY,
    }
}

/// The outline of a part of a chart or a screen in its state.
fn outline(s: &mut Scene, mark: Mark, (x, y, w, h): Place4, radius: f32) {
    match mark {
        Mark::None | Mark::Past => {}
        Mark::Hover => s.stroke(x, y, w, h, radius, 1.0, Color::white(0.28)),
        Mark::Picked => s.stroke(x, y, w, h, radius, 1.5, Color::white(1.0)),
        Mark::Right => {
            s.glow(x, y, w, h, radius, GREEN, 1.0);
            s.stroke(x, y, w, h, radius, 1.5, GREEN);
        }
        Mark::Wrong => s.stroke(x, y, w, h, radius, 1.5, AMBER),
    }
}
