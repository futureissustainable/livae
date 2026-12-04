//! Livae Sans's letter widths, read from the font files in `assets/fonts` (generated; do not edit by hand): the
//! advance of each character in thousandths of the text size, for Regular, Medium and SemiBold. With these the core
//! can place a label next to an icon or size a button to its title without asking either system to measure text.
//! Kerning is left out (it moves a word by a pixel at most), and both apps still align text inside the box they
//! are given, so a fallback font only shifts things slightly.

use super::Weight;

/// Characters 0x20 (space) to 0x7E (~), by weight.
const ASCII: [[u16; 95]; 3] = [
    [233, 283, 356, 821, 667, 800, 725, 205, 395, 395, 474, 605, 247, 349, 241, 482, 596, 340, 573, 614, 597, 592, 611, 526, 624, 596, 241, 313, 605, 605, 605, 513, 917, 694, 639, 660, 702, 596, 582, 721, 736, 317, 415, 643, 551, 855, 725, 727, 623, 726, 648, 588, 617, 698, 679, 921, 652, 627, 621, 395, 482, 395, 605, 688, 410, 526, 594, 520, 593, 541, 307, 594, 564, 240, 240, 535, 240, 871, 564, 564, 594, 594, 370, 486, 341, 564, 507, 720, 508, 507, 495, 395, 240, 395, 605],
    [227, 283, 356, 821, 667, 823, 725, 205, 395, 395, 474, 605, 278, 349, 271, 482, 609, 353, 576, 618, 613, 597, 615, 528, 637, 607, 270, 342, 605, 605, 605, 513, 917, 709, 640, 668, 702, 595, 578, 727, 737, 346, 404, 658, 550, 855, 727, 731, 633, 731, 654, 591, 621, 695, 687, 934, 674, 648, 630, 395, 482, 395, 605, 688, 410, 531, 595, 519, 596, 541, 311, 594, 564, 246, 246, 547, 246, 867, 564, 566, 595, 596, 382, 495, 338, 563, 509, 720, 513, 509, 500, 395, 240, 395, 605],
    [223, 283, 356, 821, 667, 825, 725, 205, 395, 395, 474, 605, 299, 349, 290, 482, 619, 366, 583, 621, 623, 604, 622, 532, 649, 615, 290, 352, 605, 605, 605, 513, 917, 721, 644, 672, 703, 597, 582, 731, 739, 369, 407, 672, 556, 862, 732, 734, 640, 734, 661, 596, 628, 697, 699, 944, 687, 663, 635, 395, 482, 395, 605, 688, 410, 545, 600, 525, 600, 549, 323, 601, 574, 255, 255, 562, 255, 880, 574, 570, 600, 600, 391, 502, 350, 574, 523, 741, 528, 523, 508, 395, 240, 395, 605],
];

/// Figures of one width (the font's tabular figures), by weight.
const TABULAR: [u16; 3] = [589, 589, 589];

/// Characters beyond ASCII that the games use, by weight.
fn other(c: char) -> Option<[u16; 3]> {
    Some(match c {
        '\u{00B0}' => [371, 371, 371],
        '\u{00B2}' => [368, 368, 368],
        '\u{00B3}' => [360, 360, 360],
        '\u{00B7}' => [230, 230, 230],
        '\u{00D7}' => [605, 605, 605],
        '\u{00F7}' => [605, 605, 605],
        '\u{00F6}' => [591, 591, 591],
        '\u{00FC}' => [552, 552, 552],
        '\u{00E4}' => [569, 569, 569],
        '\u{00E9}' => [571, 571, 571],
        '\u{2019}' => [273, 273, 273],
        '\u{2026}' => [580, 580, 580],
        '\u{2212}' => [605, 605, 605],
        '\u{2014}' => [877, 877, 877],
        '\u{2192}' => [693, 693, 693],
        '\u{201C}' => [449, 449, 449],
        '\u{201D}' => [449, 449, 449],
        '\u{2018}' => [273, 273, 273],
        _ => return None,
    })
}

fn row(weight: Weight) -> usize {
    match weight {
        Weight::Regular => 0,
        Weight::Medium => 1,
        Weight::SemiBold => 2,
    }
}

/// The width of `text` set at `size`: `tabular` gives every figure the same width, `caps` adds the 0.05 em tracking
/// of caps labels.
pub fn width(text: &str, size: f32, weight: Weight, tabular: bool, caps: bool) -> f32 {
    let w = row(weight);
    let mut units = 0u32;
    let mut n = 0u32;
    for c in text.chars() {
        n += 1;
        units += match c {
            '0'..='9' if tabular => TABULAR[w],
            ' '..='~' => ASCII[w][c as usize - 0x20],
            _ => other(c).map_or(600, |o| o[w]),
        } as u32;
    }
    let tracking = if caps { 0.05 * size * n as f32 } else { 0.0 };
    units as f32 * size / 1000.0 + tracking
}

/// How many lines `text` takes in a box `room` wide, broken at spaces as both apps do.
pub fn lines(text: &str, room: f32, size: f32, weight: Weight) -> usize {
    let w = |t: &str| width(t, size, weight, false, false);
    let space = w(" ");
    let (mut lines, mut used) = (1, 0.0);
    for word in text.split(' ').map(w) {
        if used > 0.0 && used + space + word > room {
            lines += 1;
            used = word;
        } else {
            used += if used > 0.0 { space + word } else { word };
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_follow_the_font() {
        // A space is narrower than a letter, an m wider than an i, heavier weights a little wider.
        let w = |t: &str| width(t, 1000.0, Weight::Regular, false, false);
        assert!(w(" ") < w("n") && w("i") < w("m"));
        assert!(width("Snooze", 14.0, Weight::SemiBold, false, false) > width("Snooze", 14.0, Weight::Regular, false, false));
        assert_eq!(w(""), 0.0);
        assert_eq!(w("ab"), w("a") + w("b"));
        // Tabular figures all share one width; the font's own figures do not.
        let t = |s: &str| width(s, 1000.0, Weight::Medium, true, false);
        assert_eq!(t("11:11"), t("00:00"));
        assert_ne!(width("11", 1000.0, Weight::Medium, false, false), width("00", 1000.0, Weight::Medium, false, false));
        // Caps tracking adds a twentieth of the size per letter; size scales everything.
        assert!((width("TARGET", 12.0, Weight::Regular, false, true) - width("TARGET", 12.0, Weight::Regular, false, false) - 3.6).abs() < 1e-3);
        assert!((width("Livae", 28.0, Weight::Medium, false, false) - 2.0 * width("Livae", 14.0, Weight::Medium, false, false)).abs() < 1e-3);
        // What the games write beyond ASCII is known too, and anything else gets a middling width.
        assert!(w("\u{00D7}") > 0.0 && w("\u{2212}") > 0.0 && w("\u{00B0}") > 0.0);
        assert_eq!(w("\u{4E2D}"), 600.0);
        // Lines break at spaces, and a word wider than the box keeps its own line.
        let one = w("word") / 100.0;
        assert_eq!((lines("word word word", one * 2.2, 10.0, Weight::Regular), lines("word", one / 2.0, 10.0, Weight::Regular), lines("", 9.0, 10.0, Weight::Regular)), (2, 1, 1));
        // A sanity anchor: "Snooze 15m" in the button style is about 75 points wide.
        let snooze = width("Snooze 15m", 14.0, Weight::Medium, false, false);
        assert!((60.0..90.0).contains(&snooze), "{snooze}");
    }
}
