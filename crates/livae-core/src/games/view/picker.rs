//! The picker inside the evening note: "Today's game" over a grid of eight tiles, two across and four down. A tile
//! shows the game's icon, its name and what it asks; once the game is finished today, a green check and the score.

use super::*;

pub const PICKER_COLUMNS: usize = 2;
pub const PICKER_ROWS: usize = 4;
const LABEL_H: f32 = 20.0;
const LABEL_GAP: f32 = 8.0;
const TILE_H: f32 = 44.0;
const COLUMN_GAP: f32 = 8.0;
const ROW_GAP: f32 = 6.0;

/// The picker's height: its label, then four rows of tiles.
pub const PICKER_HEIGHT: f32 = LABEL_H + LABEL_GAP + PICKER_ROWS as f32 * TILE_H + (PICKER_ROWS - 1) as f32 * ROW_GAP;

/// The picker, `width` wide, from its own top left. `done` are today's results; `hover` is the tile under the
/// pointer and `cursor` the one the keyboard is on.
pub fn picker(width: f32, done: &[(GameId, String)], hover: Option<GameId>, cursor: Option<GameId>) -> Scene {
    let mut s = Scene::new(width, PICKER_HEIGHT);
    s.text("Today's game", 0.0, 0.0, width, LABEL_H, LABEL, SECONDARY, Align::Left);
    let tile_w = ((width - COLUMN_GAP) / PICKER_COLUMNS as f32).floor();
    for (i, game) in GameId::ALL.into_iter().enumerate() {
        let x = (i % PICKER_COLUMNS) as f32 * (tile_w + COLUMN_GAP);
        let y = LABEL_H + LABEL_GAP + (i / PICKER_COLUMNS) as f32 * (TILE_H + ROW_GAP);
        let hot = hover == Some(game);
        s.fill(x, y, tile_w, TILE_H, R_MENU, if hot { SURFACE_HOVER } else { SURFACE });
        s.stroke(x, y, tile_w, TILE_H, R_MENU, 1.0, Color::white(0.05));
        s.icon(game.icon(), x + 12.0, y + 13.0, 18.0, if hot { TEXT } else { TERTIARY });
        let title = game.title();
        let title_w = BODY_STRONG.width(title).ceil();
        s.text(title, x + 40.0, y, title_w + 2.0, TILE_H, BODY_STRONG, TEXT, Align::Left);
        let after = x + 40.0 + title_w + 10.0;
        let right = x + tile_w - 12.0;
        match done.iter().find(|(g, _)| *g == game) {
            Some((_, result)) => {
                let w = SMALL.figures().width(result).ceil().min(right - after - 21.0).max(0.0);
                s.text(result.clone(), right - w - 1.0, y, w + 1.0, TILE_H, SMALL.figures(), SECONDARY, Align::Right);
                s.icon(Icon::Check, right - w - 21.0, y + 14.5, 15.0, GREEN);
            }
            None => s.text(game.cue(), after, y, (right - after).max(0.0), TILE_H, SMALL, TERTIARY, Align::Left),
        }
        if cursor == Some(game) {
            s.ring(x, y, tile_w, TILE_H, R_MENU);
        }
        s.hit(x, y, tile_w, TILE_H, Action::Open(game));
    }
    s
}

/// The tile the keyboard moves to from `from` with an arrow key (dx, dy), staying inside the grid.
pub fn picker_step(from: GameId, dx: isize, dy: isize) -> GameId {
    let i = GameId::ALL.iter().position(|g| *g == from).unwrap_or(0) as isize;
    let (col, row) = (i % PICKER_COLUMNS as isize + dx, i / PICKER_COLUMNS as isize + dy);
    let col = col.clamp(0, PICKER_COLUMNS as isize - 1);
    let row = row.clamp(0, PICKER_ROWS as isize - 1);
    GameId::ALL[(row * PICKER_COLUMNS as isize + col) as usize]
}
