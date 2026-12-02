use super::*;
use crate::games::{digits, lexis, pulse, timeline, verdict};
use chrono::TimeDelta;

fn day(n: i64) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 1).unwrap() + TimeDelta::days(n)
}

/// Press `action` the way a pointer does: down and up on the middle of its place.
fn press(s: &mut Session, action: Action) -> Outcome {
    let scene = s.scene();
    let hit = scene.hit_of(action).unwrap_or_else(|| panic!("{action:?} cannot be pressed in {:?}: {:?}", s.id(), scene.hits.iter().map(|h| h.action).collect::<Vec<_>>()));
    let (x, y) = (hit.x + hit.w / 2.0, hit.y + hit.h / 2.0);
    assert_eq!(scene.action_at(x, y), Some(action), "{action:?} is covered by something else");
    s.pointer_down(x, y);
    s.pointer_up(x, y)
}

fn has(s: &Session, text: &str) -> bool {
    s.scene().texts().iter().any(|t| t.contains(text))
}

fn footer(s: &Session) -> (String, String) {
    let scene = s.scene();
    let texts = scene.texts();
    (texts[texts.len() - 2].to_string(), texts[texts.len() - 1].to_string())
}

/// A single line fits its box when the font's own widths say so (with a point of slack for rounding).
fn fits(item: &Item) -> Result<(), String> {
    let Item::Text { text, w, h, size, weight, wrap, line, tabular, caps, .. } = item else { return Ok(()) };
    let width = metrics::width(text, *size, *weight, *tabular, *caps);
    if !*wrap {
        return if width <= *w + 1.0 { Ok(()) } else { Err(format!("{text:?} is {width:.0} wide in a box of {w:.0}")) };
    }
    // Wrapped: lines break at spaces, so count them the way a layout would.
    let space = metrics::width(" ", *size, *weight, false, false);
    let (mut lines, mut used) = (1, 0.0);
    for word in text.split(' ') {
        let ww = metrics::width(word, *size, *weight, false, false);
        if used > 0.0 && used + space + ww > *w {
            lines += 1;
            used = ww;
        } else {
            used += if used > 0.0 { space + ww } else { ww };
        }
    }
    let room = (*h / *line).floor() as i32;
    if lines <= room { Ok(()) } else { Err(format!("{text:?} needs {lines} lines of {line} in a box {h:.0} high")) }
}

fn check(scene: &Scene, what: &str) {
    assert!(scene.w > 0.0 && scene.h > 0.0);
    for item in &scene.items {
        if let Err(e) = fits(item) {
            panic!("{what}: {e}");
        }
        // Nothing is placed outside the panel (a glow and the thread's bow may reach a little past a box).
        let (x, y, w, h) = match *item {
            Item::Fill { x, y, w, h, .. } | Item::Stroke { x, y, w, h, .. } | Item::Text { x, y, w, h, .. } | Item::Lane { x, y, w, h } => (x, y, w, h),
            Item::Icon { x, y, size, .. } => (x, y, size, size),
            Item::Hairline { x, y, w } => (x, y, w, 1.0),
            Item::Line { x1, y1, x2, y2, .. } => (x1.min(x2), y1.min(y2), (x1 - x2).abs(), (y1 - y2).abs()),
            Item::Curve { .. } | Item::Triangle { .. } => continue,
        };
        assert!(x >= -12.0 && y >= -12.0 && x + w <= scene.w + 12.0 && y + h <= scene.h + 12.0, "{what}: {item:?} lies outside {}x{}", scene.w, scene.h);
        assert!(w >= 0.0 && h >= 0.0, "{what}: {item:?}");
    }
    for hit in &scene.hits {
        assert!(hit.x >= 0.0 && hit.y >= 0.0 && hit.x + hit.w <= scene.w + 0.5 && hit.y + hit.h <= scene.h + 0.5 && hit.w >= 28.0 && hit.h >= 28.0, "{what}: {hit:?}");
    }
}

#[test]
fn every_game_opens_with_its_header_and_footer() {
    for id in GameId::ALL {
        let s = Session::new(id, day(0));
        let scene = s.scene();
        check(&scene, id.id());
        assert_eq!((scene.w, scene.h), s.size());
        assert!(scene.h >= 480.0 && scene.h <= 700.0, "{id:?}: {} high", scene.h);
        let texts = scene.texts();
        assert_eq!((texts[0], texts[1]), (id.title(), "0:00"), "{id:?}");
        assert_eq!(footer(&s), ("Snooze 15m".to_string(), "Skip to note".to_string()), "{id:?}");
        for action in [Action::Back, Action::Dismiss, Action::Proceed] {
            assert!(scene.hit_of(action).is_some(), "{id:?} lacks {action:?}");
        }
        assert!(!s.finished() && s.result().is_none());
        assert_eq!((s.id(), s.date()), (id, day(0)));
    }
    // What a host must have room and glass for before it knows the game: the one width, the tallest height.
    let tallest = GameId::ALL.iter().map(|id| Session::new(*id, day(0)).size().1).fold(0.0, f32::max);
    assert_eq!(LARGEST, (W, tallest));
}

#[test]
fn a_year_of_every_game_fits_its_panel() {
    // Every board, milestone, estimate, duel and question, laid out and measured with the font's own widths: at
    // the start, and at the end of each game where the long texts (reasons, banners, results) show.
    for n in 0..370 {
        for id in GameId::ALL {
            let mut s = Session::new(id, day(n));
            check(&s.scene(), &format!("{id:?} on day {n}"));
            finish(&mut s);
            assert!(s.finished(), "{id:?} on day {n} did not finish");
            check(&s.scene(), &format!("{id:?} on day {n}, finished"));
        }
    }
}

/// Play a session to its end through presses (and, for Pulse, the clock).
fn finish(s: &mut Session) {
    let date = s.date();
    match s.id() {
        GameId::Digits => {
            for step in digits::puzzle(date).solution {
                let Game::Digits(g) = &s.game else { unreachable!() };
                if let Some(picked) = g.first() {
                    press(s, Action::Tile(picked));
                }
                let Game::Digits(g) = &s.game else { unreachable!() };
                let a = g.tiles().iter().position(|t| *t == Some(step.a)).unwrap();
                press(s, Action::Tile(a));
                press(s, Action::Op(step.op));
                let Game::Digits(g) = &s.game else { unreachable!() };
                let b = g.tiles().iter().enumerate().position(|(i, t)| i != a && *t == Some(step.b)).unwrap();
                press(s, Action::Tile(b));
            }
        }
        GameId::Groups => {
            for group in 0..3 {
                let Game::Groups(g) = &s.game else { unreachable!() };
                let words = g.words();
                let places: Vec<usize> = g.board()[group].words.iter().map(|w| words.iter().position(|x| x == w).unwrap()).collect();
                for p in places {
                    press(s, Action::Word(p));
                }
                check(&s.scene(), "groups, four picked");
                press(s, Action::Submit);
            }
        }
        GameId::Lexis => {
            for c in lexis::answer(date).to_uppercase().chars() {
                press(s, Action::Letter(c));
            }
            press(s, Action::Enter);
        }
        GameId::Pulse => {
            press(s, Action::Play);
            for i in 0..pulse::STEPS {
                let Game::Pulse(g) = &s.game else { unreachable!() };
                if g.is_match(i) {
                    press(s, Action::Match);
                }
                s.tick(pulse::STEP_MS);
            }
        }
        GameId::Chrono => {
            press(s, Action::Lock);
        }
        GameId::Dial => {
            for _ in 0..3 {
                press(s, Action::Lock);
                check(&s.scene(), "dial, locked");
                if !s.finished() {
                    press(s, Action::Lock);
                }
            }
        }
        GameId::Verdict => {
            for round in 0..verdict::ROUNDS {
                press(s, Action::Side(round % 2));
                check(&s.scene(), "verdict, revealed");
                if !s.finished() {
                    assert_eq!(footer(s).1, "Next duel");
                    assert_eq!(press(s, Action::Proceed), Outcome::Redraw);
                }
            }
        }
        GameId::Trivia => {
            for round in 0..3 {
                press(s, Action::Answer(round));
                check(&s.scene(), "trivia, answered");
                if !s.finished() {
                    assert_eq!(footer(s).1, "Next question");
                    assert_eq!(press(s, Action::Proceed), Outcome::Redraw);
                }
            }
        }
    }
}

#[test]
fn finishing_records_the_result_once_and_the_footer_continues() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join(state::FILE);
    for id in GameId::ALL {
        let mut s = Session::new(id, day(3)).with_store(store.clone());
        assert_eq!(press(&mut s, Action::Proceed), Outcome::Back, "{id:?}: Skip to note leaves at once");
        assert!(state::results(&store, day(3)).iter().all(|(g, _)| *g != id), "{id:?}: skipping records nothing");
        finish(&mut s);
        let result = s.result().unwrap_or_else(|| panic!("{id:?} has no result"));
        assert_eq!(state::GamesState::load(&store).result(day(3), id), Some(result.as_str()), "{id:?}");
        assert_eq!(footer(&s).1, "Continue", "{id:?}");
        // The clock stops with the game.
        let clock = s.clock();
        s.tick(5000);
        assert_eq!(s.clock(), clock, "{id:?}");
        assert_eq!(press(&mut s, Action::Proceed), Outcome::Back, "{id:?}");
    }
    let all = state::results(&store, day(3));
    assert_eq!(all.iter().map(|(g, _)| *g).collect::<Vec<_>>(), GameId::ALL);
    // The picker shows each result with its check, in place of the cue.
    let scene = picker(640.0, &all, None, None);
    check(&scene, "picker, all done");
    let texts = scene.texts();
    for (game, result) in &all {
        assert!(texts.contains(&result.as_str()), "{game:?}: {result}");
        assert!(!texts.contains(&game.cue()));
    }
    assert_eq!(scene.items.iter().filter(|i| matches!(i, Item::Icon { icon: Icon::Check, .. })).count(), 8);
    // A session without a store plays the same and writes nothing.
    let mut loose = Session::new(GameId::Trivia, day(4));
    finish(&mut loose);
    assert!(loose.finished() && state::results(&store, day(4)).is_empty());
}

#[test]
fn the_picker_is_two_by_four_with_a_cue_or_a_score() {
    let scene = picker(640.0, &[(GameId::Lexis, "3/6".to_string())], Some(GameId::Groups), Some(GameId::Dial));
    check(&scene, "picker");
    assert_eq!((scene.w, scene.h), (640.0, 222.0));
    assert_eq!(scene.texts()[0], "Today's game");
    let tiles: Vec<Hit> = GameId::ALL.iter().map(|g| scene.hit_of(Action::Open(*g)).unwrap()).collect();
    // Two columns, four rows, read across; every tile a 44 pt target.
    assert!(tiles.iter().all(|t| t.h == 44.0 && t.w == 316.0));
    assert_eq!(tiles.iter().map(|t| (t.x, t.y)).collect::<Vec<_>>(), [(0.0, 28.0), (324.0, 28.0), (0.0, 78.0), (324.0, 78.0), (0.0, 128.0), (324.0, 128.0), (0.0, 178.0), (324.0, 178.0)]);
    for g in GameId::ALL {
        assert!(scene.texts().contains(&g.title()));
        assert_eq!(scene.texts().contains(&g.cue()), g != GameId::Lexis, "{g:?}");
        assert!(scene.items.iter().any(|i| matches!(i, Item::Icon { icon, .. } if *icon == g.icon())), "{g:?} has no icon");
    }
    assert!(scene.texts().contains(&"3/6"));
    assert_eq!(scene.action_at(330.0, 100.0), Some(Action::Open(GameId::Pulse)));
    assert_eq!(scene.action_at(320.0, 100.0), None, "the gap between the columns");
    assert_eq!(scene.action_at(10.0, 10.0), None, "the label is no button");
    // The keyboard's ring is on one tile only; the hovered tile is brighter.
    assert_eq!(scene.items.iter().filter(|i| matches!(i, Item::Stroke { color, .. } if *color == Color::rgb(dark::FOCUS))).count(), 1);
    assert_eq!(scene.items.iter().filter(|i| matches!(i, Item::Fill { color, .. } if *color == SURFACE_HOVER)).count(), 1);
    // Arrow keys stay inside the grid.
    assert_eq!(picker_step(GameId::Digits, 1, 0), GameId::Groups);
    assert_eq!(picker_step(GameId::Digits, 0, 1), GameId::Lexis);
    assert_eq!(picker_step(GameId::Digits, -1, -1), GameId::Digits);
    assert_eq!(picker_step(GameId::Trivia, 1, 1), GameId::Trivia);
    assert_eq!(picker_step(GameId::Trivia, -1, -3), GameId::Digits);
    // The longest results still fit beside their titles.
    check(&picker(640.0, &[(GameId::Digits, "Exact \u{00B7} 4 steps".to_string()), (GameId::Pulse, "3-back \u{00B7} 7/7, 2 false".to_string())], None, None), "picker, long results");
}

#[test]
fn back_dismiss_and_escape_leave_the_game() {
    let mut s = Session::new(GameId::Groups, day(0));
    s.set_dismiss("Close");
    assert_eq!(footer(&s).0, "Close");
    assert_eq!(press(&mut s, Action::Back), Outcome::Back);
    assert_eq!(press(&mut s, Action::Dismiss), Outcome::Dismiss);
    assert_eq!(s.key(Key::Escape, false), Outcome::Back);
    // A press that slides off its button does nothing; one on empty glass neither.
    let hit = s.scene().hit_of(Action::Back).unwrap();
    s.pointer_down(hit.x + 4.0, hit.y + 4.0);
    assert_eq!(s.pointer_up(400.0, 300.0), Outcome::Redraw);
    s.pointer_down(545.0, 60.0);
    assert_eq!(s.pointer_up(545.0, 60.0), Outcome::Redraw);
    assert!(!s.finished());
}

#[test]
fn the_clock_counts_and_the_pointer_lights_what_it_is_over() {
    let mut s = Session::new(GameId::Trivia, day(0));
    assert!(!s.tick(400));
    assert!(!s.tick(400));
    assert!(s.tick(400), "a new second is something to draw");
    assert_eq!(s.clock(), "0:01");
    s.tick(125_000);
    assert_eq!(s.clock(), "2:06");
    // Over an answer row: the lit lane. Moving within the row changes nothing; leaving clears it.
    let row = s.scene().hit_of(Action::Answer(2)).unwrap();
    let lanes = |s: &Session| s.scene().items.iter().filter(|i| matches!(i, Item::Lane { .. })).count();
    assert_eq!(lanes(&s), 0);
    assert_eq!(s.pointer_move(row.x + 40.0, row.y + 10.0), Outcome::Redraw);
    assert_eq!(lanes(&s), 1);
    assert_eq!(s.pointer_move(row.x + 90.0, row.y + 20.0), Outcome::None);
    assert_eq!(s.pointer_leave(), Outcome::Redraw);
    assert_eq!((lanes(&s), s.pointer_leave()), (0, Outcome::None));
    // The keyboard's cursor takes over from the pointer, and the pointer takes it back.
    s.pointer_move(row.x + 40.0, row.y + 10.0);
    assert_eq!(s.key(Key::Down, false), Outcome::Redraw);
    let lane_y = |s: &Session| s.scene().items.iter().find_map(|i| if let Item::Lane { y, .. } = i { Some(*y) } else { None });
    assert_eq!(lane_y(&s), Some(s.scene().hit_of(Action::Answer(1)).unwrap().y));
    s.pointer_move(row.x + 41.0, row.y + 10.0);
    assert_eq!(lane_y(&s), Some(row.y));
}

#[test]
fn digits_by_keyboard_and_a_refused_step() {
    let mut s = Session::new(GameId::Digits, day(0));
    let p = digits::puzzle(day(0));
    assert!(has(&s, &p.target.to_string()) && has(&s, "TARGET") && has(&s, "Closest") && has(&s, "Pick a number"));
    // The smallest minus the largest is refused: a line says why and nothing is added to the trail.
    s.key(Key::Char('1'), false);
    s.key(Key::Char('-'), false);
    s.key(Key::Char('6'), false);
    assert!(has(&s, "whole number above zero"));
    s.tick(NOTICE_MS + 1);
    assert!(has(&s, "Closest"));
    // Largest times the smallest that is not 1, by the cursor: the step shows, undo takes it back.
    s.key(Key::Char('1'), false);
    s.key(Key::Char('6'), false);
    s.key(Key::Char('x'), false);
    let small = p.numbers.iter().position(|v| *v > 1).unwrap();
    s.key(Key::Char(char::from(b'1' + small as u8)), false);
    let product = p.numbers[5] * p.numbers[small];
    assert!(has(&s, &format!("{} \u{00D7} {} = ", p.numbers[5], p.numbers[small])) && has(&s, &product.to_string()));
    assert!(!has(&s, "Pick a number"));
    s.key(Key::Backspace, false);
    assert!(has(&s, "Pick a number"));
    // Arrows walk the cursor over the numbers from where the last press was; Space picks.
    s.key(Key::Char('1'), false);
    s.key(Key::Char('1'), false);
    s.key(Key::Right, false);
    s.key(Key::Space, false);
    let Game::Digits(g) = &s.game else { unreachable!() };
    assert_eq!(g.first(), Some(1));
    assert_eq!(s.key(Key::Char('?'), false), Outcome::Redraw, "any key shows the cursor");
    // Solved by its own solution: the status turns to the count of steps.
    let mut done = Session::new(GameId::Digits, day(0));
    finish(&mut done);
    assert!(has(&done, &format!("Exact in {} steps", p.solution.len())));
    assert_eq!(done.result(), Some(format!("Exact \u{00B7} {} steps", p.solution.len())));
    assert_eq!(done.key(Key::Enter, false), Outcome::Back);
}

#[test]
fn groups_shows_banners_one_away_and_the_mistakes_left() {
    let mut s = Session::new(GameId::Groups, day(0));
    let Game::Groups(g) = &s.game else { unreachable!() };
    let board = g.board();
    let place = |s: &Session, w: &str| {
        let Game::Groups(g) = &s.game else { unreachable!() };
        g.words().iter().position(|x| *x == w).unwrap()
    };
    assert!(has(&s, "Mistakes") && has(&s, "Submit") && has(&s, "Deselect"));
    assert!(s.scene().hit_of(Action::Submit).is_none(), "Submit waits for four words");
    // Three of one group and one of another: "One away", one mistake dot spent.
    for w in [board[0].words[0], board[0].words[1], board[0].words[2], board[1].words[0]] {
        let p = place(&s, w);
        press(&mut s, Action::Word(p));
    }
    let dots = |s: &Session| s.scene().items.iter().filter(|i| matches!(i, Item::Fill { w, h, color, .. } if *w == 8.0 && *h == 8.0 && *color == SECONDARY)).count();
    assert_eq!(dots(&s), 4);
    press(&mut s, Action::Submit);
    assert!(has(&s, "One away"));
    assert_eq!(dots(&s), 3);
    notice_keeps_clear(&s);
    press(&mut s, Action::Submit);
    assert!(has(&s, "Already tried"));
    assert_eq!(dots(&s), 3);
    notice_keeps_clear(&s);
    s.tick(NOTICE_MS + 1);
    assert!(!has(&s, "Already tried"));
    // Swap the odd one out by keyboard: Backspace clears, the cursor and Space pick, Enter submits.
    s.key(Key::Backspace, false);
    for w in board[0].words {
        let p = place(&s, w);
        s.cursor_to(p);
        s.key(Key::Space, false);
    }
    assert_eq!(s.key(Key::Enter, false), Outcome::Redraw);
    assert!(has(&s, &board[0].title.to_uppercase()) && has(&s, &board[0].words.join(", ")));
    let Game::Groups(g) = &s.game else { unreachable!() };
    assert_eq!((g.words().len(), g.found(), g.mistakes()), (12, 1, 1));
    // Shuffle keeps the words; arrows move by one and by a row.
    let before: std::collections::BTreeSet<&str> = g.words().into_iter().collect();
    press(&mut s, Action::Shuffle);
    let Game::Groups(g) = &s.game else { unreachable!() };
    assert_eq!(g.words().into_iter().collect::<std::collections::BTreeSet<_>>(), before);
    s.cursor_to(0);
    s.key(Key::Right, false);
    s.key(Key::Down, false);
    assert_eq!(s.cursor, 5);
    s.key(Key::Up, false);
    s.key(Key::Left, false);
    s.key(Key::Left, false);
    assert_eq!(s.cursor, 0);
    for group in &board[1..3] {
        for w in group.words {
            let p = place(&s, w);
            press(&mut s, Action::Word(p));
        }
        press(&mut s, Action::Submit);
    }
    assert!(has(&s, "Solved with 1 mistake"));
    assert_eq!(s.result().as_deref(), Some("4/4 \u{00B7} 1 miss"));
    assert_eq!(s.scene().items.iter().filter(|i| matches!(i, Item::Fill { w, h, .. } if *w == INNER && *h == 60.0)).count(), 4, "four banners");
}

/// The notice's capsule ("One away") floats in a lane of its own: a tile gap clear of the last row of words above
/// it and of the buttons below it, whatever is picked or shaking.
fn notice_keeps_clear(s: &Session) {
    let scene = s.scene();
    let capsule = scene.items.iter().find_map(|i| match i {
        Item::Fill { x, y, w, h, color, .. } if *h == TOAST_H && *color == ACTION => Some((*x, *y, *w, *h)),
        _ => None,
    });
    let (x, y, w, h) = capsule.expect("the notice's capsule");
    assert!(x >= PAD && x + w <= W - PAD, "the capsule stays inside the panel's sides");
    let mut words = 0;
    for hit in &scene.hits {
        match hit.action {
            Action::Word(_) => {
                words += 1;
                assert!(hit.y + hit.h + 8.0 <= y, "the capsule at {y} touches the word row that ends at {}", hit.y + hit.h);
            }
            Action::Submit | Action::Deselect | Action::Shuffle => assert!(hit.y >= y + h + 8.0, "the capsule ends at {}, on the {:?} button at {}", y + h, hit.action, hit.y),
            _ => {}
        }
    }
    assert!(words >= 4, "words to keep clear of");
    // The drawn tiles too (a picked one shakes sideways, never down), and the row of mistakes.
    for item in &scene.items {
        match item {
            Item::Fill { y: ty, w: tw, h: th, .. } if *th == 60.0 && *tw < INNER => assert!(ty + th + 8.0 <= y, "a tile drawn to {} under the capsule at {y}", ty + th),
            Item::Text { text, y: ty, .. } if text == "Mistakes" => assert!(*ty >= y + h + 8.0),
            _ => {}
        }
    }
}

#[test]
fn groups_notice_has_its_own_lane_on_every_board() {
    // Every board of forty days, with none, one and two groups found: a near miss says "One away" between the
    // words and the buttons, never on them.
    for n in 0..40 {
        let mut s = Session::new(GameId::Groups, day(n));
        for found in 0..3 {
            let Game::Groups(g) = &s.game else { unreachable!() };
            let (board, words) = (g.board(), g.words());
            let left: Vec<usize> = (0..4).filter(|group| !g.solved().contains(group)).collect();
            let at = |w: &str| words.iter().position(|x| *x == w).unwrap();
            let near = [at(board[left[0]].words[0]), at(board[left[0]].words[1]), at(board[left[0]].words[2]), at(board[left[1]].words[0])];
            let whole: Vec<usize> = board[left[0]].words.iter().map(|w| at(w)).collect();
            for p in near {
                press(&mut s, Action::Word(p));
            }
            press(&mut s, Action::Submit);
            assert!(has(&s, "One away"), "day {n}, {found} found");
            notice_keeps_clear(&s);
            check(&s.scene(), &format!("groups day {n}, one away with {found} found"));
            // Half faded, it is still in its lane; then it is gone.
            s.tick(NOTICE_MS - 100);
            notice_faded_keeps_its_place(&s);
            s.tick(200);
            assert!(!has(&s, "One away"));
            if found == 2 {
                break;
            }
            press(&mut s, Action::Deselect);
            for p in whole {
                press(&mut s, Action::Word(p));
            }
            press(&mut s, Action::Submit);
        }
    }
}

/// While it fades, the capsule stays where it was.
fn notice_faded_keeps_its_place(s: &Session) {
    let scene = s.scene();
    let y = scene.items.iter().find_map(|i| match i {
        Item::Text { text, y, h, .. } if text == "One away" => Some((*y, *h)),
        _ => None,
    });
    let (y, h) = y.expect("the fading notice");
    assert_eq!(h, TOAST_H);
    let last_row = scene.hits.iter().filter(|hit| matches!(hit.action, Action::Word(_))).map(|hit| hit.y + hit.h).fold(0.0, f32::max);
    let bar = scene.hit_of(Action::Deselect).or(scene.hit_of(Action::Shuffle)).unwrap().y;
    assert!(last_row + 8.0 <= y && y + h + 8.0 <= bar, "{last_row} / {y}..{} / {bar}", y + h);
}

#[test]
fn lexis_types_on_both_keyboards_and_says_what_is_wrong() {
    let mut s = Session::new(GameId::Lexis, day(0));
    let answer = lexis::answer(day(0)).to_uppercase();
    assert_eq!(s.scene().hits.iter().filter(|h| matches!(h.action, Action::Letter(_))).count(), 26);
    // Too short, then no word: a line for each, and the letters stay to be corrected.
    s.key(Key::Char('q'), false);
    press(&mut s, Action::Letter('Z'));
    assert_eq!(s.key(Key::Enter, false), Outcome::Redraw);
    assert!(has(&s, "Not enough letters"));
    for c in "xvk".chars() {
        s.key(Key::Char(c), false);
    }
    press(&mut s, Action::Enter);
    assert!(has(&s, "Not in the word list"));
    let Game::Lexis(g) = &s.game else { unreachable!() };
    assert_eq!((g.typing(), g.rows().len()), ("QZXVK", 0));
    for _ in 0..4 {
        s.key(Key::Backspace, false);
    }
    press(&mut s, Action::Erase);
    // A real word that is not the answer: marked, and its letters colour the keys.
    let other = ["crane", "about", "light"].into_iter().find(|w| w.to_uppercase() != answer).unwrap();
    for c in other.chars() {
        s.key(Key::Char(c), false);
    }
    s.key(Key::Enter, false);
    let Game::Lexis(g) = &s.game else { unreachable!() };
    assert_eq!(g.rows().len(), 1);
    assert_eq!(g.rows()[0].1, lexis::score(other, &answer));
    assert_eq!(s.key(Key::Char('1'), false), Outcome::Redraw);
    for c in answer.chars() {
        s.key(Key::Char(c.to_ascii_lowercase()), false);
    }
    s.key(Key::Enter, false);
    assert_eq!(s.result().as_deref(), Some("2/6"));
    assert!(s.scene().hits.iter().all(|h| !matches!(h.action, Action::Letter(_))), "the keyboard is done");
    assert_eq!(s.key(Key::Enter, false), Outcome::Back);
    // Six misses show the word.
    let mut lost = Session::new(GameId::Lexis, day(0));
    let misses: Vec<&str> = ["crane", "about", "light", "would", "seven", "funny", "major"].into_iter().filter(|w| w.to_uppercase() != answer).take(6).collect();
    for w in misses {
        for c in w.chars() {
            lost.key(Key::Char(c), false);
        }
        lost.key(Key::Enter, false);
    }
    assert_eq!(lost.result().as_deref(), Some("X/6"));
    assert!(lost.scene().texts().contains(&answer.as_str()));
}

#[test]
fn pulse_runs_on_the_clock_and_space_is_match() {
    let mut s = Session::new(GameId::Pulse, day(0));
    assert!(has(&s, "2-back") && has(&s, "3-back") && has(&s, "0 / 20") && has(&s, "Same square as 2 steps back? Match."));
    assert!(s.scene().hit_of(Action::Match).is_none(), "Match waits for Play");
    s.key(Key::Char('3'), false);
    assert!(has(&s, "Same square as 3 steps back? Match."));
    s.key(Key::Char('2'), false);
    // Space starts the round; then it is Match.
    assert_eq!(s.key(Key::Space, false), Outcome::Redraw);
    assert!(has(&s, "1 / 20"));
    let lit = |s: &Session| s.scene().items.iter().filter(|i| matches!(i, Item::Fill { w, h, color, .. } if *w == 88.0 && *h == 88.0 && *color == ACTION)).count();
    assert_eq!(lit(&s), 1);
    assert!(s.tick(pulse::LIT_MS));
    assert_eq!(lit(&s), 0, "the grid rests between squares");
    s.key(Key::Space, false);
    assert!(has(&s, "Not a match"), "the first step can never be a match");
    assert!(s.tick(pulse::STEP_MS - pulse::LIT_MS));
    assert!(has(&s, "2 / 20"));
    // Pausing holds the step; leaving the panel pauses too.
    press(&mut s, Action::Play);
    assert!(has(&s, "Paused"));
    s.tick(60_000);
    assert!(has(&s, "2 / 20"));
    s.key(Key::Char('p'), false);
    s.pause();
    let Game::Pulse(g) = &s.game else { unreachable!() };
    assert!(!g.running());
    // A whole perfect round.
    let mut done = Session::new(GameId::Pulse, day(0));
    finish(&mut done);
    let Game::Pulse(g) = &done.game else { unreachable!() };
    assert_eq!((g.hits(), g.misses(), g.false_alarms()), (g.matches(), 0, 0));
    assert!(has(&done, &format!("{0} of {0} matches caught", g.matches())));
    assert_eq!(done.key(Key::Enter, false), Outcome::Back);
}

#[test]
fn chrono_swaps_moves_locks_and_shows_why() {
    let mut s = Session::new(GameId::Chrono, day(0));
    let five = timeline::events(day(0));
    assert!(has(&s, "Earliest on top") && has(&s, "Lock order") && has(&s, "Drag a card to its place, press two cards to swap them"));
    assert!(five.iter().all(|e| has(&s, e.title) && has(&s, e.place) && !has(&s, &timeline::year_label(e.year))), "years stay hidden until the lock");
    // Two presses swap two cards.
    press(&mut s, Action::Card(0));
    assert!(s.scene().hit_of(Action::Shift(1)).is_some() && s.scene().hit_of(Action::Shift(-1)).is_none(), "the top card can only go down");
    press(&mut s, Action::Card(3));
    let Game::Chrono(g) = &s.game else { unreachable!() };
    assert_eq!((g.rows(), g.picked()), ([3, 1, 2, 0, 4], None));
    // A picked card moves with its arrows and with the keyboard.
    press(&mut s, Action::Card(3));
    press(&mut s, Action::Shift(-1));
    s.key(Key::Up, false);
    let Game::Chrono(g) = &s.game else { unreachable!() };
    assert_eq!((g.rows(), g.picked()), ([3, 0, 1, 2, 4], Some(1)));
    s.key(Key::Space, false);
    s.key(Key::Down, false);
    let Game::Chrono(g) = &s.game else { unreachable!() };
    assert_eq!((g.picked(), s.cursor), (None, 2), "put down: the arrows move only the cursor");
    // Sort it by the keyboard (pick, move, put down), then lock with Enter.
    let mut order = g.rows();
    for target in 0..5 {
        let earliest = (target..5).min_by_key(|r| five[order[*r]].year).unwrap();
        s.cursor_to(earliest);
        s.key(Key::Space, false);
        for _ in target..earliest {
            s.key(Key::Up, false);
        }
        s.key(Key::Space, false);
        let Game::Chrono(g) = &s.game else { unreachable!() };
        order = g.rows();
    }
    assert_eq!(s.key(Key::Enter, false), Outcome::Redraw);
    assert_eq!(s.result().as_deref(), Some("5/5"));
    assert!(has(&s, "exact") && has(&s, "True order") && !has(&s, "off"));
    assert!(five.iter().all(|e| has(&s, &timeline::year_label(e.year))));
    let first = five[order[0]];
    assert!(has(&s, &format!("{}, {}", first.title, timeline::year_label(first.year))) && has(&s, first.why));
    // Down shows the next card's reason; a press on a card does the same.
    s.key(Key::Down, false);
    assert!(has(&s, five[order[1]].why));
    press(&mut s, Action::Card(4));
    assert!(has(&s, five[order[4]].why));
    press(&mut s, Action::Truth);
    assert!(has(&s, "My order"));
    s.key(Key::Char('t'), false);
    assert!(has(&s, "True order"));
    assert_eq!(s.key(Key::Enter, false), Outcome::Back);
    // Locked as dealt: the thread bows where the true order jumps, and the tally adds up to five.
    let mut dealt = Session::new(GameId::Chrono, day(0));
    press(&mut dealt, Action::Lock);
    let Game::Chrono(g) = &dealt.game else { unreachable!() };
    let (exact, close, off) = g.tally();
    assert_eq!(exact + close + off, 5);
    assert!(dealt.scene().items.iter().any(|i| matches!(i, Item::Curve { .. })), "the dealt order is never sorted");
}

/// Where the card titled `title` is drawn now (its top), gliding or carried.
fn card_top(s: &Session, title: &str) -> f32 {
    s.scene().items.iter().find_map(|i| match i {
        Item::Text { text, y, .. } if text == title => Some(*y - 9.0),
        _ => None,
    }).unwrap_or_else(|| panic!("no card {title:?}"))
}

fn chrono_rows(s: &Session) -> [usize; 5] {
    let Game::Chrono(g) = &s.game else { unreachable!() };
    g.rows()
}

/// Let every glide finish, frame by frame; the cards must be at rest well within half a second.
fn settle(s: &mut Session) {
    let mut frames = 0;
    while s.animating() {
        assert!(s.tick(16), "a glide is something to draw");
        frames += 1;
        assert!(frames <= 30, "a glide takes too long");
    }
}

#[test]
fn chrono_drags_a_card_to_its_row_and_the_others_glide_aside() {
    let mut s = Session::new(GameId::Chrono, day(0));
    let five = timeline::events(day(0));
    let title = |card: usize| five[card].title;
    let place = |s: &Session, row: usize| s.scene().hit_of(Action::Card(row)).unwrap();
    let (top, pitch) = (place(&s, 0).y, place(&s, 1).y - place(&s, 0).y);
    let rest = |row: usize| top + row as f32 * pitch;
    let (x, grip) = (place(&s, 0).x + 200.0, 20.0);
    assert_eq!((top, pitch), (TOP, 64.0));
    assert!(!s.animating());

    // A press that barely moves stays a press: the card is picked, as before.
    s.pointer_down(x, rest(0) + grip);
    assert_eq!(s.pointer_move(x, rest(0) + grip + 3.0), Outcome::None);
    assert_eq!(s.pointer_up(x, rest(0) + grip + 3.0), Outcome::Redraw);
    let Game::Chrono(g) = &s.game else { unreachable!() };
    assert_eq!((g.rows(), g.picked()), ([0, 1, 2, 3, 4], Some(0)));
    assert!(!s.animating());

    // Past the slop it is a drag: the pick is let go, the card follows the pointer over an empty row of its own.
    s.pointer_down(x, rest(0) + grip);
    assert_eq!(s.pointer_move(x, rest(0) + grip + 10.0), Outcome::Redraw);
    let Game::Chrono(g) = &s.game else { unreachable!() };
    assert_eq!((g.rows(), g.picked()), ([0, 1, 2, 3, 4], None));
    assert_eq!(card_top(&s, title(0)), rest(0) + 10.0);
    let scene = s.scene();
    assert!(scene.items.iter().any(|i| matches!(i, Item::Stroke { y, color, .. } if *y == rest(0) && *color == Color::white(0.10))), "its row waits, empty");
    assert!(scene.hit_of(Action::Shift(1)).is_none(), "no arrows on a carried card");
    // It is drawn last of the cards, over them, on an opaque fill with a shadow.
    let last_title = scene.items.iter().rev().find_map(|i| match i {
        Item::Text { text, .. } if five.iter().any(|e| e.title == text) => Some(text.as_str()),
        _ => None,
    });
    assert_eq!(last_title, Some(title(0)));
    assert!(scene.items.iter().any(|i| matches!(i, Item::Fill { y, color, .. } if *y == rest(0) + 10.0 && color.a == 1.0)));
    check(&scene, "chrono, a card carried");

    // More than half a row down: it takes row 1, and the card that was there glides up from where it was.
    assert_eq!(s.pointer_move(x, rest(0) + grip + 40.0), Outcome::Redraw);
    assert_eq!(chrono_rows(&s), [1, 0, 2, 3, 4]);
    assert_eq!((card_top(&s, title(0)), card_top(&s, title(1))), (rest(0) + 40.0, rest(1)));
    assert!(s.animating(), "the host ticks every frame now");
    assert!(s.tick(16));
    let on_the_way = card_top(&s, title(1));
    assert!(on_the_way < rest(1) && on_the_way > rest(0), "{on_the_way}");
    assert!(s.tick(16));
    assert!(card_top(&s, title(1)) < on_the_way, "closer with every frame");
    settle(&mut s);
    assert_eq!(card_top(&s, title(1)), rest(0));
    assert_eq!(card_top(&s, title(0)), rest(0) + 40.0, "the carried card waits for the pointer, not the clock");

    // Far below the panel: it stops at the last row, and everything it passed has moved up one.
    s.pointer_move(x, rest(0) + 2000.0);
    assert_eq!(chrono_rows(&s), [1, 2, 3, 4, 0]);
    assert_eq!(card_top(&s, title(0)), rest(4));
    assert_eq!(s.pointer_leave(), Outcome::None, "leaving the panel does not drop it");
    // Back up to just under row 2, and let go: it lands on row 2 and glides the last points home.
    s.pointer_move(x, rest(2) + grip + 6.0);
    assert_eq!(chrono_rows(&s), [1, 2, 0, 3, 4]);
    assert_eq!(s.pointer_up(x, rest(2) + grip + 6.0), Outcome::Redraw);
    let Game::Chrono(g) = &s.game else { unreachable!() };
    assert_eq!((g.rows(), g.picked(), s.cursor), ([1, 2, 0, 3, 4], None, 2), "let go: put down, not picked");
    assert_eq!(card_top(&s, title(0)), rest(2) + 6.0);
    settle(&mut s);
    for (row, card) in [1, 2, 0, 3, 4].into_iter().enumerate() {
        assert_eq!(card_top(&s, title(card)), rest(row));
    }
    assert_eq!(s.pointer_move(x, rest(4) + grip), Outcome::Redraw, "let go: the pointer only lights what it is over");
    assert_eq!(chrono_rows(&s), [1, 2, 0, 3, 4]);
    check(&s.scene(), "chrono, after a drag");

    // Upwards too, from the bottom to the top in one go.
    s.pointer_down(x, rest(4) + grip);
    s.pointer_move(x, rest(0) + grip - 30.0);
    assert_eq!(chrono_rows(&s), [4, 1, 2, 0, 3]);
    assert_eq!(card_top(&s, title(4)), rest(0), "never above the first row");
    s.pointer_up(x, rest(0) + grip - 30.0);
    settle(&mut s);

    // The other ways still work, and glide the same: two presses swap, the arrows and the keys move one row.
    press(&mut s, Action::Card(0));
    press(&mut s, Action::Card(4));
    assert_eq!(chrono_rows(&s), [3, 1, 2, 0, 4]);
    assert!(s.animating());
    assert_eq!((card_top(&s, title(3)), card_top(&s, title(4))), (rest(4), rest(0)), "both start where they were");
    settle(&mut s);
    assert_eq!((card_top(&s, title(3)), card_top(&s, title(4))), (rest(0), rest(4)));
    press(&mut s, Action::Card(1));
    press(&mut s, Action::Shift(1));
    assert_eq!(chrono_rows(&s), [3, 2, 1, 0, 4]);
    // Mid-glide the arrows are pressed where the row rests, so a second press lands without waiting.
    assert!(s.animating());
    assert_eq!(s.scene().hit_of(Action::Shift(1)).unwrap().y, rest(2) + 12.0);
    press(&mut s, Action::Shift(1));
    s.key(Key::Down, false);
    let Game::Chrono(g) = &s.game else { unreachable!() };
    assert_eq!((g.rows(), g.picked()), ([3, 2, 0, 4, 1], Some(4)));
    s.key(Key::Space, false);
    settle(&mut s);
    assert_eq!(card_top(&s, title(1)), rest(4));

    // A drag that ends where it began changes nothing; one cut short by the panel going away is dropped in place.
    s.pointer_down(x, rest(1) + grip);
    s.pointer_move(x, rest(1) + grip + 20.0);
    s.pointer_up(x, rest(1) + grip + 20.0);
    assert_eq!(chrono_rows(&s), [3, 2, 0, 4, 1]);
    s.pointer_down(x, rest(1) + grip);
    s.pointer_move(x, rest(3) + grip);
    assert_eq!(chrono_rows(&s), [3, 0, 4, 2, 1]);
    s.pause();
    assert!(!s.animating());
    assert_eq!(s.pointer_move(x, rest(0) + grip), Outcome::Redraw);
    assert_eq!(chrono_rows(&s), [3, 0, 4, 2, 1], "nothing is carried any more");
    assert_eq!(card_top(&s, title(2)), rest(3));

    // Locked, the cards stay: a press with a pull only shows that card's reason.
    press(&mut s, Action::Lock);
    s.pointer_down(x, rest(0) + grip);
    assert_eq!(s.pointer_move(x, rest(3) + grip), Outcome::Redraw);
    s.pointer_up(x, rest(3) + grip);
    assert_eq!(chrono_rows(&s), [3, 0, 4, 2, 1]);
    assert!(!s.animating() && s.finished());
}

#[test]
fn chrono_glides_by_the_clock_not_by_the_frame_count() {
    // The same 96 ms in six frames or in one coarse tick leave a card at the same place, give or take a point.
    let glide = |frames: &[u32]| {
        let mut s = Session::new(GameId::Chrono, day(0));
        let title = timeline::events(day(0))[0].title;
        press(&mut s, Action::Card(0));
        press(&mut s, Action::Card(4));
        let from = card_top(&s, title);
        for ms in frames {
            s.tick(*ms);
        }
        (from, card_top(&s, title))
    };
    let (from, fine) = glide(&[16; 6]);
    let (_, coarse) = glide(&[96]);
    assert_eq!(from, TOP);
    assert!(fine > from + 150.0 && fine < TOP + 256.0, "most of the way to the last row after 96 ms: {fine}");
    assert!((fine - coarse).abs() < 1.0, "{fine} against {coarse}");
}

#[test]
fn dial_drags_nudges_locks_and_adds_up() {
    let mut s = Session::new(GameId::Dial, day(0));
    let Game::Dial(g) = &s.game else { unreachable!() };
    let p = g.prompt();
    assert!(has(&s, p.q) && has(&s, "Lock guess") && has(&s, "Drag the needle") && has(&s, " / 300"));
    assert!(!has(&s, p.why));
    // A press on the ruler puts the needle there; dragging follows the pointer, also outside the ruler.
    let well = s.scene().hit_of(Action::Ruler).unwrap();
    let (x0, x1, y) = (PAD + 20.0, W - PAD - 20.0, well.y + 50.0);
    s.pointer_down(x0, y);
    let value = |s: &Session| {
        let Game::Dial(g) = &s.game else { unreachable!() };
        g.value()
    };
    assert_eq!(value(&s), p.min);
    assert_eq!(s.pointer_move((x0 + x1) / 2.0, y - 300.0), Outcome::Redraw);
    assert_eq!(value(&s), p.start());
    s.pointer_move(x1 + 500.0, y);
    assert_eq!(value(&s), p.max);
    assert_eq!(s.pointer_move(x1 + 600.0, y), Outcome::None, "already at the end");
    assert_eq!(s.pointer_up(x1 + 600.0, y), Outcome::Redraw);
    assert_eq!(s.pointer_move(x0, y), Outcome::None, "the drag is over: the needle stays");
    assert_eq!(value(&s), p.max);
    // The buttons and the arrows step; Shift steps ten.
    press(&mut s, Action::Nudge(-1));
    s.key(Key::Left, false);
    s.key(Key::Left, true);
    assert!((value(&s) - (p.max - 12.0 * p.step)).abs() < 1e-9);
    s.key(Key::Right, false);
    assert!((value(&s) - (p.max - 11.0 * p.step)).abs() < 1e-9);
    // On the mark: 100 points, the truth and the takeaway show, the needle is fixed.
    let Game::Dial(g) = &mut s.game else { unreachable!() };
    g.set(p.answer);
    assert_eq!(s.key(Key::Enter, false), Outcome::Redraw);
    assert!(has(&s, "Next round") && has(&s, p.why) && has(&s, "Exact") && has(&s, ", 100 points") && has(&s, "100"));
    assert!(s.scene().hit_of(Action::Ruler).is_none() && s.scene().hit_of(Action::Nudge(1)).is_none());
    assert!(s.scene().items.iter().any(|i| matches!(i, Item::Triangle { color, .. } if *color == GREEN)), "the truth's marker");
    // Two more rounds left where they start: the bracket and the signed distance show.
    press(&mut s, Action::Lock);
    let Game::Dial(g) = &s.game else { unreachable!() };
    let (p2, start) = (g.prompt(), g.prompt().start());
    assert!(has(&s, p2.q) && has(&s, "Lock guess"));
    s.key(Key::Space, false);
    let sign = if start > p2.answer { "+" } else { "\u{2212}" };
    assert!(has(&s, &format!("{sign}{}", p2.with_unit((start - p2.answer).abs()))), "{:?}", s.scene().texts());
    assert!(has(&s, &format!("You said {}, ", p2.with_unit(start))) && has(&s, &p2.off(start)));
    s.key(Key::Enter, false);
    s.key(Key::Enter, false);
    let Game::Dial(g) = &s.game else { unreachable!() };
    let total = g.total();
    assert!(s.finished() && total >= 100);
    assert_eq!(s.result(), Some(format!("{total}/300")));
    assert!(has(&s, &format!("{total} of 300 today")));
    assert!(s.scene().hit_of(Action::Lock).is_none());
    assert_eq!(s.key(Key::Enter, false), Outcome::Back);
}

#[test]
fn verdict_reveals_both_values_and_keeps_the_streak() {
    let mut s = Session::new(GameId::Verdict, day(0));
    let Game::Verdict(g) = &s.game else { unreachable!() };
    let (duel, sides, winner) = (g.duel(), g.sides(), g.winner());
    assert!(has(&s, duel.q) && has(&s, sides[0].title) && has(&s, sides[1].sub) && has(&s, "or"));
    assert!(!has(&s, sides[0].shown) && !has(&s, duel.why) && !has(&s, &duel.gap()), "nothing is given away");
    // The arrow for the winning side: both values, the gap, the takeaway, a green mark and a streak of 1.
    assert_eq!(s.key(if winner == 0 { Key::Left } else { Key::Right }, false), Outcome::Redraw);
    assert!(has(&s, sides[0].shown) && has(&s, sides[1].shown) && has(&s, duel.why) && has(&s, &duel.gap()) && has(&s, duel.axis));
    assert!(s.scene().items.iter().any(|i| matches!(i, Item::Icon { icon: Icon::Check, .. })));
    assert_eq!(footer(&s).1, "Next duel");
    assert!(s.scene().hit_of(Action::Side(0)).is_none(), "answered: the cards are closed");
    s.key(Key::Left, false);
    let Game::Verdict(g) = &s.game else { unreachable!() };
    assert_eq!((g.round(), g.streak(), g.results()), (0, 1, &[true][..]));
    // Enter goes on; a wrong pick shows the cross and ends the streak.
    assert_eq!(s.key(Key::Enter, false), Outcome::Redraw);
    let Game::Verdict(g) = &s.game else { unreachable!() };
    let wrong = 1 - g.winner();
    press(&mut s, Action::Side(wrong));
    assert!(s.scene().items.iter().any(|i| matches!(i, Item::Icon { icon: Icon::X, .. })));
    let Game::Verdict(g) = &s.game else { unreachable!() };
    assert_eq!((g.round(), g.streak()), (1, 0));
    for _ in 2..5 {
        s.key(Key::Space, false);
        let Game::Verdict(g) = &s.game else { unreachable!() };
        let right = g.winner();
        s.key(Key::Char(if right == 0 { '1' } else { '2' }), false);
    }
    assert_eq!(s.result().as_deref(), Some("4/5"));
    assert_eq!(footer(&s).1, "Continue");
    assert_eq!(s.key(Key::Enter, false), Outcome::Back);
}

#[test]
fn trivia_marks_right_and_wrong_and_says_why() {
    let mut s = Session::new(GameId::Trivia, day(0));
    let Game::Trivia(g) = &s.game else { unreachable!() };
    let (q, correct) = (g.question(), g.correct());
    assert!(has(&s, q.q) && has(&s, &q.topic.label().to_uppercase()) && q.options.iter().all(|o| has(&s, o)) && !has(&s, q.why));
    // A wrong row by the pointer: the cross on it, the check on the right one, the reason under the hairline.
    let wrong = (correct + 1) % 4;
    press(&mut s, Action::Answer(wrong));
    let scene = s.scene();
    let icon_y = |icon: Icon| scene.items.iter().find_map(|i| matches!(i, Item::Icon { icon: k, .. } if *k == icon).then(|| if let Item::Icon { y, .. } = i { *y } else { 0.0 }));
    let row_y = |i: usize| TOP + 108.0 + i as f32 * 48.0 + 16.0;
    assert_eq!((icon_y(Icon::X), icon_y(Icon::Check)), (Some(row_y(wrong)), Some(row_y(correct))));
    assert!(has(&s, q.why));
    assert_eq!(footer(&s).1, "Next question");
    assert!(s.scene().hit_of(Action::Answer(0)).is_none());
    // The keyboard for the rest: Enter goes on, a letter or a number answers, the arrows and Enter too.
    assert_eq!(s.key(Key::Enter, false), Outcome::Redraw);
    let Game::Trivia(g) = &s.game else { unreachable!() };
    let right = g.correct();
    s.key(Key::Char(char::from(b'a' + right as u8)), false);
    s.key(Key::Space, false);
    let Game::Trivia(g) = &s.game else { unreachable!() };
    let right = g.correct();
    s.key(Key::Up, false);
    for _ in 0..right {
        s.key(Key::Down, false);
    }
    s.key(Key::Enter, false);
    assert_eq!(s.result().as_deref(), Some("2/3"));
    assert_eq!(footer(&s).1, "Continue");
    assert_eq!(s.key(Key::Enter, false), Outcome::Back);
}

// What the views look like, for checking by eye without a Mac or a PC:
// `LIVAE_PROOF_DIR=dir cargo test -p livae-core -- --ignored games_proof` writes one HTML page with every view as
// SVG (the real font, icons and lane), over a black desktop with a wash of colour, as a panel sits on glass.

fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            out.push(if k <= chunk.len() { T[(n >> (18 - 6 * k) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

fn css(c: Color) -> String {
    format!("rgba({},{},{},{:.3})", c.r, c.g, c.b, c.a)
}

fn esc(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn svg(scene: &Scene, dx: f32, dy: f32) -> String {
    let mut out = String::new();
    for item in &scene.items {
        match item {
            Item::Fill { x, y, w, h, radius, color } => out += &format!(r#"<rect x="{}" y="{}" width="{w}" height="{h}" rx="{radius}" fill="{}"/>"#, x + dx, y + dy, css(*color)),
            Item::Stroke { x, y, w, h, radius, width, color } => {
                out += &format!(r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="none" stroke="{}" stroke-width="{width}"/>"#, x + dx + width / 2.0, y + dy + width / 2.0, w - width, h - width, (radius - width / 2.0).max(0.0), css(*color))
            }
            Item::Line { x1, y1, x2, y2, width, color } => {
                out += &format!(r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{}" stroke-width="{width}" stroke-linecap="round"/>"#, x1 + dx, y1 + dy, x2 + dx, y2 + dy, css(*color))
            }
            Item::Curve { from, c1, c2, to, width, color } => {
                out += &format!(r#"<path d="M{} {} C{} {},{} {},{} {}" fill="none" stroke="{}" stroke-width="{width}" stroke-linecap="round"/>"#, from.0 + dx, from.1 + dy, c1.0 + dx, c1.1 + dy, c2.0 + dx, c2.1 + dy, to.0 + dx, to.1 + dy, css(*color))
            }
            Item::Triangle { a, b, c, color } => out += &format!(r#"<polygon points="{},{} {},{} {},{}" fill="{}"/>"#, a.0 + dx, a.1 + dy, b.0 + dx, b.1 + dy, c.0 + dx, c.1 + dy, css(*color)),
            Item::Text { x, y, w, h, text, size, weight, color, align, wrap, line, tabular, caps } => {
                let weight = match weight {
                    Weight::Regular => 400,
                    Weight::Medium => 500,
                    Weight::SemiBold => 600,
                };
                let justify = match align {
                    Align::Left => "flex-start",
                    Align::Center => "center",
                    Align::Right => "flex-end",
                };
                let ta = match align {
                    Align::Left => "left",
                    Align::Center => "center",
                    Align::Right => "right",
                };
                let extra = format!("{}{}", if *tabular { "font-variant-numeric:tabular-nums;" } else { "" }, if *caps { "letter-spacing:.05em;" } else { "" });
                let inner = if *wrap {
                    format!(r#"<div style="width:{w}px;height:{h}px;overflow:hidden;line-height:{line}px;text-align:{ta}">{}</div>"#, esc(text))
                } else {
                    format!(r#"<div style="width:{w}px;height:{h}px;display:flex;align-items:center;justify-content:{justify}"><span style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis">{}</span></div>"#, esc(text))
                };
                out += &format!(r#"<foreignObject x="{}" y="{}" width="{w}" height="{h}"><div xmlns="http://www.w3.org/1999/xhtml" style="font:{weight} {size}px 'Livae Sans';color:{};{extra}">{inner}</div></foreignObject>"#, x + dx, y + dy, css(*color))
            }
            Item::Icon { icon, x, y, size, color } => {
                let img = crate::icons::icon(*icon, (size * 3.0) as u32, [color.r, color.g, color.b]);
                out += &format!(r#"<image x="{}" y="{}" width="{size}" height="{size}" opacity="{}" href="data:image/png;base64,{}"/>"#, x + dx, y + dy, color.a, base64(&img.png()))
            }
            Item::Lane { x, y, w, h } => {
                let img = crate::paint::lane(*w, *h, 2.0);
                out += &format!(r#"<image x="{}" y="{}" width="{w}" height="{h}" href="data:image/png;base64,{}"/>"#, x + dx, y + dy, base64(&img.png()))
            }
            Item::Hairline { x, y, w } => out += &format!(r#"<rect x="{}" y="{}" width="{w}" height="1" fill="url(#hair)"/>"#, x + dx, y + dy),
        }
    }
    out
}

fn page(title: &str, scene: &Scene) -> String {
    let (w, h) = (scene.w, scene.h);
    format!(
        r##"<figure><figcaption>{title}</figcaption><svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">
<defs><linearGradient id="hair" x1="0" x2="1"><stop offset="0" stop-color="#fff" stop-opacity=".17"/><stop offset=".45" stop-color="#fff" stop-opacity=".08"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
<linearGradient id="glass" x1="0" x2="0" y1="0" y2="1"><stop offset="0" stop-color="#000" stop-opacity=".92"/><stop offset="1" stop-color="#000" stop-opacity=".72"/></linearGradient></defs>
<rect width="{w}" height="{h}" rx="30" fill="url(#glass)"/><rect x=".5" y=".5" width="{}" height="{}" rx="29.5" fill="none" stroke="rgba(255,255,255,.14)"/>
{}</svg></figure>"##,
        w - 1.0,
        h - 1.0,
        svg(scene, 0.0, 0.0)
    )
}

#[test]
#[ignore]
fn games_proof() {
    let Some(dir) = std::env::var_os("LIVAE_PROOF_DIR").map(std::path::PathBuf::from) else { return };
    std::fs::create_dir_all(&dir).unwrap();
    let fonts = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts").canonicalize().unwrap();
    let face = |weight: u32, file: &str| format!("@font-face{{font-family:'Livae Sans';font-weight:{weight};src:url('file://{}/{file}')}}", fonts.display());
    let date = std::env::var("LIVAE_PROOF_DATE").ok().and_then(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok()).unwrap_or(day(0));
    let mut pages: Vec<(String, String)> = Vec::new();
    let mut add = |name: &str, scene: &Scene| pages.push((name.to_string(), page(name, scene)));

    let done: Vec<(GameId, String)> = vec![(GameId::Lexis, "3/6".into()), (GameId::Dial, "264/300".into()), (GameId::Digits, "Exact \u{00B7} 4 steps".into())];
    add("picker", &picker(640.0, &done, Some(GameId::Groups), None));
    for id in GameId::ALL {
        let mut s = Session::new(id, date);
        s.tick(7000);
        add(&format!("{}-1-start", id.id()), &s.scene());
        // A telling middle state of each.
        match id {
            GameId::Digits => {
                press(&mut s, Action::Tile(0));
                press(&mut s, Action::Op(digits::Op::Mul));
                press(&mut s, Action::Tile(5));
                press(&mut s, Action::Op(digits::Op::Add));
            }
            GameId::Groups => {
                let Game::Groups(g) = &s.game else { unreachable!() };
                let (board, words) = (g.board(), g.words());
                let at = |w: &str| words.iter().position(|x| *x == w).unwrap();
                let picks: Vec<usize> = board[1].words.iter().map(|w| at(w)).collect();
                for p in picks {
                    press(&mut s, Action::Word(p));
                }
                press(&mut s, Action::Submit);
                let Game::Groups(g) = &s.game else { unreachable!() };
                let words = g.words();
                let near: Vec<usize> = [board[0].words[0], board[0].words[1], board[0].words[2], board[2].words[0]].iter().map(|w| words.iter().position(|x| x == w).unwrap()).collect();
                for p in near {
                    press(&mut s, Action::Word(p));
                }
                press(&mut s, Action::Submit);
            }
            GameId::Lexis => {
                for w in ["crane", "drips"] {
                    for c in w.chars() {
                        s.key(Key::Char(c), false);
                    }
                    s.key(Key::Enter, false);
                }
                s.key(Key::Char('s'), false);
                s.key(Key::Char('t'), false);
                s.pointer_move(1.0, 1.0);
            }
            GameId::Pulse => {
                press(&mut s, Action::Play);
                for i in 0..6 {
                    let Game::Pulse(g) = &s.game else { unreachable!() };
                    if g.is_match(i) && i != 3 {
                        press(&mut s, Action::Match);
                    }
                    s.tick(pulse::STEP_MS);
                }
                s.tick(300);
            }
            GameId::Chrono => {
                // A picked card with its arrows; then a card carried down past one neighbour, over the next.
                press(&mut s, Action::Card(1));
                add("chrono-2-picked", &s.scene());
                press(&mut s, Action::Card(1));
                let hit = s.scene().hit_of(Action::Card(1)).unwrap();
                s.pointer_down(hit.x + 200.0, hit.y + 30.0);
                s.pointer_move(hit.x + 200.0, hit.y + 30.0 + 90.0);
                s.tick(1000);
            }
            GameId::Dial => {
                s.pointer_down(380.0, 420.0);
                s.pointer_up(380.0, 420.0);
            }
            GameId::Verdict | GameId::Trivia => {
                let hit = s.scene().hit_of(if id == GameId::Verdict { Action::Side(1) } else { Action::Answer(1) }).unwrap();
                s.pointer_move(hit.x + 30.0, hit.y + 20.0);
            }
        }
        add(&format!("{}-2-playing", id.id()), &s.scene());
        match id {
            GameId::Chrono | GameId::Dial => {
                press(&mut s, Action::Lock);
            }
            GameId::Verdict => {
                let Game::Verdict(g) = &s.game else { unreachable!() };
                let wrong = 1 - g.winner();
                press(&mut s, Action::Side(wrong));
            }
            GameId::Trivia => {
                let Game::Trivia(g) = &s.game else { unreachable!() };
                let wrong = (g.correct() + 1) % 4;
                press(&mut s, Action::Answer(wrong));
            }
            _ => {}
        }
        if matches!(id, GameId::Chrono | GameId::Dial | GameId::Verdict | GameId::Trivia) {
            add(&format!("{}-3-revealed", id.id()), &s.scene());
        }
        let mut end = Session::new(id, date);
        end.tick(83_000);
        finish(&mut end);
        add(&format!("{}-4-finished", id.id()), &end.scene());
    }
    drop(add);
    let style = format!(
        "{}{}{}body{{margin:0;background:#000;color:#a1a4aa;font:13px 'Livae Sans'}}main{{display:flex;flex-wrap:wrap;gap:32px;padding:32px;background:radial-gradient(40% 30% at 20% 30%,#3a3024,transparent),radial-gradient(40% 40% at 80% 70%,#1f2a36,transparent),#000}}figure{{margin:0}}figcaption{{margin:0 0 8px 4px}}",
        face(400, "LivaeSans-Regular.ttf"),
        face(500, "LivaeSans-Medium.ttf"),
        face(600, "LivaeSans-SemiBold.ttf")
    );
    for (name, body) in &pages {
        std::fs::write(dir.join(format!("{name}.html")), format!("<!doctype html><meta charset=utf-8><style>{style}</style><main>{body}</main>")).unwrap();
    }
    let all: String = pages.iter().map(|(_, b)| b.as_str()).collect();
    std::fs::write(dir.join("all.html"), format!("<!doctype html><meta charset=utf-8><style>{style}</style><main>{all}</main>")).unwrap();
}
