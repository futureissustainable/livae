//! Verdict's duels. Each is one small design drawn twice, and the two sides differ in one thing only, so there is a
//! right answer and a right reason. A side is 246 x 294 points; its text keeps 16 from the edges.

use crate::games::verdict::{Duel, Reason, ART};
use crate::games::view::{Align, Color, Scene, Style, Weight, ACTION, AMBER, BLUE, GREEN, INK, RED, SECONDARY, SURFACE, SURFACE_HOVER, SURFACE_STRONG, TERTIARY, TEXT, YELLOW};
use Reason::{Clarity, Contrast, Hierarchy, Proportion};
use Weight::{Medium, Regular};

const X: f32 = 16.0;
const W: f32 = ART.0 - 2.0 * X;

const fn d(q: &'static str, reason: Reason, why: (&'static str, &'static str), art: fn(&mut Scene, bool)) -> Duel {
    Duel { q, reason, why, art }
}

/// Wrapped text from `y` down; `h` is room for its lines.
fn words(s: &mut Scene, y: f32, h: f32, text: &str, size: f32, weight: Weight, color: Color) {
    s.paragraph(text, X, y, W, h, Style::new(size, weight, (size * 1.4).round()), color, Align::Left);
}

/// One line across the side.
fn line(s: &mut Scene, y: f32, text: &str, size: f32, weight: Weight, color: Color) {
    s.text(text, X, y, W, (size * 1.5).round(), Style::new(size, weight, 0.0), color, Align::Left);
}

/// A name on the left, a figure on the right.
fn row(s: &mut Scene, y: f32, name: &str, figure: &str, size: f32, weight: Weight, color: Color) {
    line(s, y, name, size, weight, color);
    s.text(figure, X, y, W, (size * 1.5).round(), Style::new(size, weight, 0.0), color, Align::Right);
}

/// A button: the lit one, or a quiet one.
fn button(s: &mut Scene, y: f32, text: &str, lit: bool) {
    s.fill(X, y, W, 40.0, 20.0, if lit { ACTION } else { SURFACE_HOVER });
    s.text(text, X, y, W, 40.0, Style::new(14.0, Medium, 0.0), if lit { INK } else { TEXT }, Align::Center);
}

/// Words that can be pressed, without a button around them.
fn link(s: &mut Scene, y: f32, text: &str) {
    s.text(text, X, y, W, 28.0, Style::new(14.0, Regular, 0.0), SECONDARY, Align::Center);
}

fn field(s: &mut Scene, y: f32, text: &str, edge: Color) {
    s.fill(X, y, W, 38.0, 7.1, SURFACE);
    s.stroke(X, y, W, 38.0, 7.1, 1.0, edge);
    s.text(text, X + 12.0, y, W - 24.0, 38.0, Style::new(14.0, Regular, 0.0), SECONDARY, Align::Left);
}

/// A headline with a line under it: most duels in words.
fn pitch(s: &mut Scene, head: &str, sub: &str) {
    words(s, 78.0, 102.0, head, 24.0, Medium, TEXT);
    words(s, 194.0, 60.0, sub, 14.0, Regular, SECONDARY);
}

const EDGE: Color = Color::white(0.15);
const WOOD: Color = Color::rgb([0x5c, 0x4b, 0x3c]);
const ROOF: Color = Color::rgb([0x17, 0x18, 0x1a]);
const GLOW: Color = Color::rgb([0xf6, 0xc6, 0x82]);
const SAND: Color = Color::rgb([0xd8, 0xcb, 0xb6]);

/// A wooden wall at dusk with its roof, on the ground.
fn wall(s: &mut Scene, top: f32, bottom: f32) {
    let sky = Color::rgb([0x1d, 0x1f, 0x23]);
    s.fill(0.0, 0.0, ART.0, 40.0, 17.0, sky);
    s.fill(0.0, 20.0, ART.0, bottom - 20.0, 0.0, sky);
    s.fill(0.0, bottom, ART.0, 4.0, 0.0, Color::rgb([0x2a, 0x2b, 0x2d]));
    s.fill(28.0, top, 190.0, bottom - top, 0.0, WOOD);
    for i in 1..24 {
        let x = 28.0 + i as f32 * 8.0;
        s.line(x - 0.5, top, x - 0.5, bottom, 1.0, Color::black(0.28));
    }
    s.fill(20.0, top - 9.0, 206.0, 9.0, 0.0, ROOF);
}

fn opening(s: &mut Scene, (x, y, w, h): (f32, f32, f32, f32)) {
    s.fill(x, y, w, h, 0.0, ROOF);
    s.fill(x + 2.0, y + 2.0, w - 4.0, h - 4.0, 0.0, GLOW);
}

pub const DUELS: &[Duel] = &[
    // Hierarchy: what is read first.
    d("Which checkout is stronger?", Hierarchy, ("The number you came for is first.", "The total is more than twice as large as the rows under it. On the other card four lines shout equally."), |s, strong| {
        if strong {
            line(s, 24.0, "Total, VAT included", 14.0, Regular, SECONDARY);
            line(s, 46.0, "1,840 EUR", 34.0, Medium, TEXT);
            row(s, 160.0, "Table", "1,290", 14.0, Regular, SECONDARY);
            row(s, 186.0, "Delivery", "550", 14.0, Regular, SECONDARY);
        } else {
            for (i, (name, figure)) in [("Table", "1,290"), ("Delivery", "550"), ("VAT", "included"), ("Total", "1,840")].into_iter().enumerate() {
                row(s, 24.0 + i as f32 * 34.0, name, figure, 18.0, Medium, TEXT);
            }
        }
        button(s, 234.0, "Pay", true);
    }),
    d("Which message is stronger?", Hierarchy, ("One way forward, and it is the obvious one.", "Three equal buttons ask the reader to compare. The other card has already chosen the usual next step."), |s, strong| {
        words(s, 36.0, 66.0, "Your offer is ready", 22.0, Medium, TEXT);
        line(s, 70.0, "Valid until 30 June", 14.0, Regular, SECONDARY);
        button(s, 138.0, "Open the offer", true);
        if strong {
            link(s, 190.0, "Download as PDF");
            link(s, 222.0, "Send to a colleague");
        } else {
            button(s, 186.0, "Download as PDF", true);
            button(s, 234.0, "Send to a colleague", true);
        }
    }),
    d("Which product card is stronger?", Hierarchy, ("Name, then price, then the rest.", "Size and tone put the facts in order. With one size for all, the eye has to read every line."), |s, strong| {
        s.fill(X, 16.0, W, 110.0, 10.0, WOOD);
        s.fill(X + 60.0, 62.0, 94.0, 10.0, 2.0, SAND);
        s.fill(X + 68.0, 72.0, 6.0, 42.0, 0.0, SAND);
        s.fill(X + 140.0, 72.0, 6.0, 42.0, 0.0, SAND);
        if strong {
            line(s, 140.0, "Oak table", 24.0, Medium, TEXT);
            line(s, 178.0, "1,290 EUR", 18.0, Medium, TEXT);
            line(s, 220.0, "Solid oak, 200 x 90 cm", 14.0, Regular, TERTIARY);
            line(s, 242.0, "Ships in two weeks", 14.0, Regular, TERTIARY);
        } else {
            for (i, text) in ["Oak table", "1,290 EUR", "Solid oak, 200 x 90 cm", "Ships in two weeks"].into_iter().enumerate() {
                line(s, 144.0 + i as f32 * 30.0, text, 17.0, Regular, TEXT);
            }
        }
    }),
    d("Which overview is stronger?", Hierarchy, ("One number leads, the others explain it.", "Four tiles of one size leave the question open: which of these should I act on?"), |s, strong| {
        if strong {
            line(s, 28.0, "Leads this week", 14.0, Regular, SECONDARY);
            line(s, 50.0, "48", 64.0, Medium, TEXT);
            line(s, 146.0, "12 more than last week", 14.0, Regular, GREEN);
            row(s, 204.0, "Cost of a lead", "41 EUR", 14.0, Regular, SECONDARY);
            row(s, 232.0, "Offers sent", "19", 14.0, Regular, SECONDARY);
        } else {
            for (i, (name, figure)) in [("Leads", "48"), ("Last week", "36"), ("Cost of a lead", "41"), ("Offers sent", "19")].into_iter().enumerate() {
                let (x, y) = (X + (i % 2) as f32 * 111.0, 40.0 + (i / 2) as f32 * 111.0);
                s.fill(x, y, 103.0, 103.0, 10.0, SURFACE);
                s.text(figure, x, y + 22.0, 103.0, 36.0, Style::new(26.0, Medium, 0.0), TEXT, Align::Center);
                s.text(name, x, y + 62.0, 103.0, 20.0, Style::new(13.0, Regular, 0.0), SECONDARY, Align::Center);
            }
        }
    }),
    d("Which email gets an answer?", Hierarchy, ("The question is the first line.", "Someone who reads only one line still knows what to do, and by when. The reasons can wait."), |s, strong| {
        let (ask, rest) = ("Can you approve the drawings by Friday?", "The factory has a free slot from Monday. If we miss it, the next one is in five weeks.");
        if strong {
            words(s, 40.0, 78.0, ask, 18.0, Medium, TEXT);
            words(s, 128.0, 100.0, rest, 15.0, Regular, SECONDARY);
        } else {
            words(s, 40.0, 190.0, &format!("{rest} {ask}"), 15.0, Regular, SECONDARY);
        }
    }),
    d("Which price list is stronger?", Hierarchy, ("It says where most people end up.", "One plan is lit and named, so the other two become a step down and a step up."), |s, strong| {
        for (i, (name, price)) in [("Basic", "9 EUR"), ("Team", "19 EUR"), ("Company", "49 EUR")].into_iter().enumerate() {
            let lit = strong && i == 1;
            let y = [28.0, 106.0, 198.0][i];
            let h = if i == 1 { 80.0 } else { 66.0 };
            s.fill(X, y, W, h, 11.0, if lit { ACTION } else { SURFACE_HOVER });
            let ink = if lit { INK } else { TEXT };
            s.text(name, X + 14.0, y + if lit { 12.0 } else { 0.0 }, 120.0, if lit { 26.0 } else { h }, Style::new(16.0, Medium, 0.0), ink, Align::Left);
            s.text(price, X, y, W - 14.0, h, Style::new(16.0, Medium, 0.0), ink, Align::Right);
            if lit {
                s.text("Most teams choose this", X + 14.0, y + 40.0, 150.0, 24.0, Style::new(12.0, Regular, 0.0), ink, Align::Left);
            }
        }
    }),
    d("Which poster is stronger?", Hierarchy, ("What, when, where, in that order of size.", "From across the street you read the first line, from the door the second, at the wall the rest."), |s, strong| {
        let parts = [("Open house", 38.0, 64.0), ("Saturday, 10 to 16", 20.0, 140.0), ("Lindenweg 12, Graz", 14.0, 180.0), ("Coffee is on us", 14.0, 204.0)];
        for (i, (text, size, y)) in parts.into_iter().enumerate() {
            if strong {
                line(s, y, text, size, if i < 2 { Medium } else { Regular }, if i < 2 { TEXT } else { SECONDARY });
            } else {
                line(s, 76.0 + i as f32 * 38.0, text, 19.0, Medium, TEXT);
            }
        }
    }),
    d("Which list is stronger?", Hierarchy, ("Two headings sort five tasks.", "You see at once what is for today. In the flat list you have to read each date."), |s, strong| {
        let tasks = [("Call the crane company", "today"), ("Send the offer", "today"), ("Order the windows", "Friday"), ("Book the truck", "Friday"), ("Pay the architect", "Monday")];
        if strong {
            for (i, (text, _)) in tasks.into_iter().enumerate() {
                line(s, [52.0, 80.0, 162.0, 190.0, 218.0][i], text, 15.0, Regular, TEXT);
            }
            line(s, 24.0, "Today", 13.0, Medium, YELLOW);
            line(s, 134.0, "This week", 13.0, Medium, TERTIARY);
        } else {
            for (i, (text, when)) in tasks.into_iter().enumerate() {
                words(s, 24.0 + i as f32 * 48.0, 44.0, &format!("{text}, {when}"), 15.0, Regular, TEXT);
            }
        }
    }),
    d("Which notification is stronger?", Hierarchy, ("The news is the headline.", "Who sent it and when is small print. The other card spends its largest line on saying that there is a message."), |s, strong| {
        s.fill(X, 84.0, W, 126.0, 17.0, SURFACE_HOVER);
        let (big, small) = if strong { ("Delivery moved to Tuesday", "From the crane company, 14:20") } else { ("You have a new message", "Crane company: delivery moved to Tuesday, 14:20") };
        s.paragraph(big, X + 16.0, 100.0, W - 32.0, 50.0, Style::new(17.0, Medium, 24.0), TEXT, Align::Left);
        s.paragraph(small, X + 16.0, 154.0, W - 32.0, 36.0, Style::new(13.0, Regular, 18.0), SECONDARY, Align::Left);
    }),
    d("Which plan page is stronger?", Hierarchy, ("The steps are numbered and the current one is open.", "The detail shows only where you are. Four open paragraphs make every step look like now."), |s, strong| {
        let steps = [("1  Plan", "Choose the rooms with us."), ("2  Permit", "We file the papers for you."), ("3  Build", "Fourteen weeks in the hall."), ("4  Deliver", "Set up in one day.")];
        let mut y = 30.0;
        for (i, (name, text)) in steps.into_iter().enumerate() {
            let now = i == 1;
            line(s, y, name, if strong && now { 20.0 } else { 16.0 }, Medium, if !strong || now { TEXT } else { TERTIARY });
            if strong && !now {
                y += 44.0;
            } else {
                line(s, y + 30.0, text, 14.0, Regular, SECONDARY);
                y += if strong { 78.0 } else { 62.0 };
            }
        }
    }),
    // Contrast: what stands apart from what.
    d("Which dialog is stronger?", Contrast, ("One action is lit.", "Grey on grey reads as switched off, and both buttons look the same."), |s, strong| {
        words(s, 64.0, 56.0, "Send the contract to Anna?", 19.0, Medium, TEXT);
        if strong {
            button(s, 150.0, "Send", true);
            link(s, 200.0, "Not yet");
        } else {
            for (y, text) in [(150.0, "Send"), (198.0, "Not yet")] {
                s.fill(X, y, W, 40.0, 20.0, Color::rgb([0x2c, 0x2d, 0x2f]));
                s.text(text, X, y, W, 40.0, Style::new(14.0, Medium, 0.0), Color::rgb([0x77, 0x79, 0x7e]), Align::Center);
            }
        }
    }),
    d("Which page is stronger?", Contrast, ("You can read it without trying.", "Dim text looks calm in a mock-up and tires the eye in use. Quiet is a tone lower, not six."), |s, strong| {
        line(s, 40.0, "Before we start", 20.0, Medium, TEXT);
        words(s, 82.0, 170.0, "Please clear a lane four metres wide from the road to the slab. The truck needs it for about two hours, and the crane stands beside it.", 15.0, Regular, if strong { SECONDARY } else { Color::white(0.24) });
    }),
    d("Which cover is stronger?", Contrast, ("The title has its own dark ground.", "White on a bright picture disappears wherever the picture is light. A shade under the text fixes every photo."), |s, strong| {
        s.fill(0.0, 0.0, ART.0, ART.1, 17.0, SAND);
        s.fill(40.0, 60.0, 166.0, 100.0, 0.0, Color::rgb([0xe9, 0xe0, 0xd0]));
        s.fill(64.0, 84.0, 40.0, 50.0, 0.0, Color::rgb([0xc2, 0xb2, 0x98]));
        s.fill(142.0, 84.0, 40.0, 76.0, 0.0, Color::rgb([0xc2, 0xb2, 0x98]));
        if strong {
            let shade = Color::rgb([0x2c, 0x29, 0x25]);
            s.fill(0.0, 176.0, ART.0, ART.1 - 196.0, 0.0, shade);
            s.fill(0.0, 200.0, ART.0, ART.1 - 200.0, 17.0, shade);
        }
        words(s, 196.0, 66.0, "Living in a garden, all year", 22.0, Medium, Color::white(1.0));
    }),
    d("Which chart makes its point?", Contrast, ("One bar is lit, the others step back.", "Five colours say five things are important. One colour says: look here."), |s, strong| {
        line(s, 28.0, "Friday brings the most leads", 15.0, Medium, TEXT);
        let paint = [BLUE, AMBER, GREEN, RED, YELLOW];
        for (i, (name, h)) in [("M", 70.0), ("T", 84.0), ("W", 62.0), ("T", 90.0), ("F", 150.0)].into_iter().enumerate() {
            let x = X + i as f32 * 44.0;
            let color = if !strong { paint[i] } else if i == 4 { ACTION } else { SURFACE_STRONG };
            s.fill(x, 240.0 - h, 36.0, h, 4.0, color);
            s.text(name, x, 246.0, 36.0, 20.0, Style::new(13.0, Regular, 0.0), SECONDARY, Align::Center);
        }
    }),
    d("Which form helps more?", Contrast, ("The field in trouble stands out.", "A red edge and a red line lead straight to it. In one grey, the whole form looks fine."), |s, strong| {
        let bad = if strong { RED } else { EDGE };
        line(s, 40.0, "Name", 14.0, Regular, TEXT);
        field(s, 64.0, "Ana Pop", EDGE);
        line(s, 122.0, "Phone", 14.0, Regular, TEXT);
        field(s, 146.0, "0744 12", bad);
        line(s, 188.0, "Four digits are missing", 13.0, Regular, if strong { RED } else { TERTIARY });
        button(s, 230.0, "Send", true);
    }),
    d("Which choice is clearer to the eye?", Contrast, ("The chosen one changes colour, not shade.", "A slightly lighter grey is gone on a bright day or a cheap screen."), |s, strong| {
        line(s, 30.0, "Facade", 14.0, Regular, SECONDARY);
        for (i, name) in ["Larch", "Dark thermowood", "Metal"].into_iter().enumerate() {
            let y = 62.0 + i as f32 * 64.0;
            let on = i == 1;
            let lit = strong && on;
            s.fill(X, y, W, 54.0, 11.0, if lit { ACTION } else if on { Color::white(0.085) } else { SURFACE });
            s.text(name, X + 16.0, y, W - 32.0, 54.0, Style::new(15.0, Medium, 0.0), if lit { INK } else { TEXT }, Align::Left);
        }
    }),
    d("In which text do you find the link?", Contrast, ("The link looks like a link.", "It is brighter and underlined. If it has the colour of the sentence, only luck finds it."), |s, strong| {
        words(s, 78.0, 66.0, "The plot must be reachable for a truck of 16.5 m.", 15.0, Regular, SECONDARY);
        let text = "See what the truck needs";
        line(s, 152.0, text, 15.0, if strong { Medium } else { Regular }, if strong { Color::white(1.0) } else { SECONDARY });
        if strong {
            let w = Style::new(15.0, Medium, 0.0).width(text);
            s.line(X, 174.0, X + w, 174.0, 1.0, Color::white(0.7));
        }
    }),
    d("Which sale price is stronger?", Contrast, ("Old is faded, new is bright.", "Both prices in one tone make the buyer work out which one counts."), |s, strong| {
        line(s, 70.0, "Oak table", 18.0, Medium, TEXT);
        let old = if strong { TERTIARY } else { TEXT };
        line(s, 108.0, "1,490 EUR", 26.0, Medium, old);
        if strong {
            s.line(X, 128.0, X + Style::new(26.0, Medium, 0.0).width("1,490 EUR"), 128.0, 1.5, TERTIARY);
        }
        line(s, 152.0, "1,290 EUR", 26.0, Medium, if strong { GREEN } else { TEXT });
    }),
    d("Which calendar is stronger?", Contrast, ("Today is the only light spot.", "A thin ring in the same grey has to be looked for. Today should find you."), |s, strong| {
        line(s, 28.0, "December", 17.0, Medium, TEXT);
        for i in 0..28 {
            let (x, y) = (X + (i % 7) as f32 * 31.0, 76.0 + (i / 7) as f32 * 46.0);
            let today = i == 10;
            if today && strong {
                s.fill(x, y, 28.0, 28.0, 14.0, ACTION);
            } else if today {
                s.stroke(x, y, 28.0, 28.0, 14.0, 1.0, Color::white(0.12));
            }
            s.text((i + 1).to_string(), x, y, 28.0, 28.0, Style::new(13.0, if today && strong { Medium } else { Regular }, 0.0), if today && strong { INK } else { SECONDARY }, Align::Center);
        }
    }),
    // Clarity: whether the words say it.
    d("Which headline is stronger?", Clarity, ("It says what you will see.", "You can check \"every invoice that is late\". You cannot check \"reinvent\"."), |s, strong| {
        if strong {
            pitch(s, "See every invoice that is late.", "Connect your bank. The list is ready in two minutes.");
        } else {
            pitch(s, "Reinvent how your finance team works.", "One intelligent platform for modern, connected teams.");
        }
    }),
    d("Which question is safer to answer?", Clarity, ("The buttons say what they do.", "Read only the buttons: \"Delete 3 photos\" still makes sense, \"OK\" does not."), |s, strong| {
        let (q, yes, no) = if strong { ("Delete 3 photos?", "Delete 3 photos", "Keep them") } else { ("Are you sure?", "OK", "Cancel") };
        line(s, 72.0, q, 20.0, Medium, TEXT);
        button(s, 146.0, yes, true);
        button(s, 194.0, no, false);
    }),
    d("Which error message is stronger?", Clarity, ("What happened, and what to do now.", "A code helps the maker. \"Try another card\" helps the person who wants to pay."), |s, strong| {
        if strong {
            pitch(s, "Your bank declined the card.", "Nothing was charged. Try another card, or call your bank.");
        } else {
            pitch(s, "Something went wrong.", "Error 402. The request could not be processed at this time.");
        }
    }),
    d("Which price is stronger?", Clarity, ("The whole price, with no star.", "\"From\" and a footnote say: the real number comes later. That is when people leave."), |s, strong| {
        if strong {
            pitch(s, "49 EUR a month. Cancel any time.", "Everything is included, also support by phone.");
        } else {
            pitch(s, "From 49 EUR* a month.", "*Depending on scope, term and the options chosen.");
        }
    }),
    d("Which delivery line is stronger?", Clarity, ("A day, not a sum to do.", "\"5 to 7 working days\" makes every reader count past the weekend. You know the date, so write it."), |s, strong| {
        if strong {
            pitch(s, "With you by Tuesday, 14 October.", "The driver calls an hour before.");
        } else {
            pitch(s, "Ships within 5 to 7 working days.", "Delivery times may vary.");
        }
    }),
    d("Which benefit is stronger?", Clarity, ("A morning you can picture.", "Nobody wants a thermal envelope. They want to walk barefoot in January."), |s, strong| {
        if strong {
            pitch(s, "21 °C in every room, in January.", "Without a radiator under the window.");
        } else {
            pitch(s, "Advanced thermal envelope system.", "Next-generation performance for demanding climates.");
        }
    }),
    d("Which empty page is stronger?", Clarity, ("It tells you how to fill it.", "An empty page is the first thing a new user sees. Give them the first step."), |s, strong| {
        if strong {
            line(s, 76.0, "No orders yet", 20.0, Medium, TEXT);
            words(s, 112.0, 60.0, "Share your shop link to get the first one.", 15.0, Regular, SECONDARY);
            button(s, 186.0, "Copy the link", true);
        } else {
            line(s, 118.0, "No data available", 20.0, Medium, TEXT);
            line(s, 152.0, "0 results", 15.0, Regular, SECONDARY);
        }
    }),
    d("Which form ends better?", Clarity, ("The button names what you get.", "\"Submit\" is what the form does. \"Get the price list\" is why you filled it in."), |s, strong| {
        line(s, 60.0, "Email", 14.0, Regular, TEXT);
        field(s, 86.0, "ana@example.com", EDGE);
        button(s, 146.0, if strong { "Get the price list" } else { "Submit" }, true);
    }),
    d("Which subject line gets opened?", Clarity, ("You know it is yours, and until when.", "Capitals and exclamation marks are what junk mail looks like."), |s, strong| {
        s.fill(X, 92.0, W, 106.0, 12.0, SURFACE_HOVER);
        let (from, text) = ("Nord Homes", if strong { "Your offer for 48 m², valid to 30 June" } else { "IMPORTANT information about your request!!" });
        s.text(from, X + 14.0, 104.0, W - 28.0, 20.0, Style::new(13.0, Regular, 0.0), SECONDARY, Align::Left);
        s.paragraph(text, X + 14.0, 130.0, W - 28.0, 50.0, Style::new(16.0, Medium, 22.0), TEXT, Align::Left);
    }),
    d("Which proof is stronger?", Clarity, ("A number can be checked.", "\"Many happy customers\" fits every company that ever was."), |s, strong| {
        if strong {
            pitch(s, "214 homes since 2019. Visit any of them.", "We give you the address of the nearest one.");
        } else {
            pitch(s, "Trusted by many happy customers.", "Quality and passion in everything we do.");
        }
    }),
    d("Which form gets the phone number?", Clarity, ("It says what the number is for.", "\"Required\" is an order. \"So the driver can call\" is a reason, and a limit."), |s, strong| {
        line(s, 84.0, "Phone", 15.0, Medium, TEXT);
        line(s, 108.0, if strong { "So the driver can call you" } else { "This field is required" }, 14.0, Regular, SECONDARY);
        field(s, 138.0, "+43", EDGE);
    }),
    d("Which waiting screen is stronger?", Clarity, ("You know how long and what comes after.", "The same minute feels shorter when you can see its end."), |s, strong| {
        if strong {
            words(s, 84.0, 60.0, "Checking your plot, about a minute", 19.0, Medium, TEXT);
            s.fill(X, 156.0, W, 6.0, 3.0, SURFACE_STRONG);
            s.fill(X, 156.0, W * 0.6, 6.0, 3.0, ACTION);
            line(s, 176.0, "Next: your first floor plan", 14.0, Regular, SECONDARY);
        } else {
            words(s, 84.0, 60.0, "Please wait, this may take some time", 19.0, Medium, TEXT);
            s.fill(X, 156.0, W, 6.0, 3.0, SURFACE_STRONG);
            line(s, 176.0, "Processing", 14.0, Regular, SECONDARY);
        }
    }),
    // Proportion: sizes, gaps and lines that fit together.
    d("Which facade is stronger?", Proportion, ("One head line, one width.", "Every opening starts at the same height and the door is a window made longer. The other has four sizes and four heights."), |s, strong| {
        wall(s, 112.0, 218.0);
        let openings = if strong {
            [(44.0, 130.0, 30.0, 50.0), (84.0, 130.0, 30.0, 50.0), (124.0, 130.0, 30.0, 88.0), (164.0, 130.0, 30.0, 50.0)]
        } else {
            [(40.0, 122.0, 24.0, 30.0), (78.0, 138.0, 46.0, 34.0), (134.0, 132.0, 22.0, 86.0), (170.0, 118.0, 34.0, 58.0)]
        };
        openings.into_iter().for_each(|o| opening(s, o));
    }),
    d("Which house is stronger?", Proportion, ("The windows stand on each other.", "Two floors share their vertical lines, so the house reads as one. Shifted windows look like two houses stacked."), |s, strong| {
        wall(s, 62.0, 232.0);
        for floor in 0..2 {
            for i in 0..3 {
                let shift = if strong || floor == 1 { 0.0 } else { [-10.0, 14.0, 6.0][i] };
                opening(s, (50.0 + i as f32 * 56.0 + shift, 84.0 + floor as f32 * 80.0, 34.0, if floor == 1 && i == 1 { 68.0 } else { 46.0 }));
            }
        }
    }),
    d("Which form is stronger?", Proportion, ("Each label is close to its own box.", "Six points to its own field, four times that to the one above. With equal gaps it could belong to either."), |s, strong| {
        for (i, (name, text)) in [("Street", "Lindenweg 12"), ("City", "Graz"), ("Phone", "+43")].into_iter().enumerate() {
            let y = 24.0 + i as f32 * 90.0;
            line(s, y + if strong { 0.0 } else { -9.0 }, name, 14.0, Regular, TEXT);
            field(s, y + 27.0, text, EDGE);
        }
    }),
    d("Which card is stronger?", Proportion, ("The text has room on every side.", "Equal space around makes it one object. Pressed into a corner, it looks like a mistake."), |s, strong| {
        s.fill(X, 72.0, W, 150.0, 12.0, SURFACE_HOVER);
        let (dx, dy) = if strong { (22.0, 22.0) } else { (4.0, 3.0) };
        s.text("Site visit", X + dx, 72.0 + dy, 150.0, 26.0, Style::new(17.0, Medium, 0.0), TEXT, Align::Left);
        s.paragraph("We measure the access and the slope, and you get the result the same day.", X + dx, 104.0 + dy, W - 44.0, 80.0, Style::new(14.0, Regular, 20.0), SECONDARY, Align::Left);
    }),
    d("Which photo is placed better?", Proportion, ("It is cropped, not squeezed.", "A picture pulled to fit its frame makes everything in it wrong. Cut the edges and keep the shape."), |s, strong| {
        let (fx, fy, fw, fh) = (X, 42.0, W, 150.0);
        s.fill(fx, fy, fw, fh, 0.0, Color::rgb([0x2b, 0x33, 0x3d]));
        s.fill(fx, fy + 112.0, fw, 38.0, 0.0, Color::rgb([0x2e, 0x38, 0x2c]));
        // The same house and moon, as they are or squeezed to half their width.
        let k = if strong { 1.0 } else { 0.45 };
        let mid = fx + fw / 2.0;
        s.fill(mid - 60.0 * k, fy + 62.0, 120.0 * k, 50.0, 0.0, WOOD);
        s.fill(mid - 66.0 * k, fy + 55.0, 132.0 * k, 7.0, 0.0, ROOF);
        for i in 0..3 {
            s.fill(mid - 48.0 * k + i as f32 * 36.0 * k, fy + 74.0, 24.0 * k, 24.0, 0.0, GLOW);
        }
        s.fill(mid + 64.0 * k, fy + 18.0, 22.0 * k, 22.0, 11.0, SAND);
        line(s, 206.0, "House by the lake", 17.0, Medium, TEXT);
        line(s, 234.0, "48 m², built in 2025", 14.0, Regular, SECONDARY);
    }),
    d("Which price table is stronger?", Proportion, ("The digits stand in columns.", "Aligned on the right, the longest number is the largest. Centred, you have to read each one."), |s, strong| {
        line(s, 34.0, "Extras, EUR", 15.0, Medium, TEXT);
        for (i, (name, figure)) in [("Terrace", "4,200"), ("Stairs", "850"), ("Solar roof", "11,900"), ("Shade", "1,350")].into_iter().enumerate() {
            let y = 78.0 + i as f32 * 42.0;
            line(s, y, name, 15.0, Regular, SECONDARY);
            let style = Style::new(15.0, Medium, 0.0).figures();
            s.text(figure, X + 124.0, y, 90.0, 22.0, style, TEXT, if strong { Align::Right } else { Align::Center });
        }
    }),
    d("Which button is stronger?", Proportion, ("The sign is as tall as the word.", "Next to small text, a large mark shouts over it and pushes it off the middle."), |s, strong| {
        words(s, 60.0, 56.0, "Add a room to your plan", 19.0, Medium, TEXT);
        let (size, thick, gap) = if strong { (12.0, 1.75, 10.0) } else { (34.0, 5.0, 8.0) };
        let (y, h) = (146.0, 48.0);
        s.fill(X, y, W, h, 24.0, ACTION);
        let tw = Style::new(15.0, Medium, 0.0).width("Add room").ceil();
        let x = X + ((W - tw - gap - size) / 2.0).round();
        let mid = y + h / 2.0;
        s.line(x, mid, x + size, mid, thick, INK);
        s.line(x + size / 2.0, mid - size / 2.0, x + size / 2.0, mid + size / 2.0, thick, INK);
        s.text("Add room", x + size + gap, y, tw + 2.0, h, Style::new(15.0, Medium, 0.0), INK, Align::Left);
    }),
    d("Which paragraph is easier to read?", Proportion, ("The lines have air between them.", "About one and a half times the letter size is right. Tighter than that, the eye slips to the wrong line."), |s, strong| {
        let text = "We pour the slab in spring and let it dry for four weeks. The house arrives on one truck and is lifted into place before noon. By evening the lights are on.";
        s.paragraph(text, X, 46.0, W, 210.0, Style::new(15.0, Regular, if strong { 23.0 } else { 16.0 }), SECONDARY, Align::Left);
    }),
    d("Which page is easier to scan?", Proportion, ("A heading stays with its own text.", "Little space under it, much above it. Set halfway, it belongs to neither."), |s, strong| {
        for (i, (name, text)) in [("Delivery", "One truck, one day."), ("Foundation", "Screws or a slab."), ("Guarantee", "Five years, in writing.")].into_iter().enumerate() {
            let y = 36.0 + i as f32 * 80.0;
            line(s, y, name, 17.0, Medium, TEXT);
            line(s, y + if strong { 26.0 } else { 40.0 }, text, 14.0, Regular, SECONDARY);
        }
    }),
    d("Which gallery is stronger?", Proportion, ("One size, one gap.", "Four equal pictures form a block. Uneven ones make you look at the gaps."), |s, strong| {
        let tiles = if strong {
            [(X, 42.0, 103.0, 99.0), (X + 111.0, 42.0, 103.0, 99.0), (X, 149.0, 103.0, 99.0), (X + 111.0, 149.0, 103.0, 99.0)]
        } else {
            [(X, 42.0, 92.0, 108.0), (X + 108.0, 50.0, 106.0, 86.0), (X + 6.0, 156.0, 108.0, 84.0), (X + 118.0, 148.0, 90.0, 100.0)]
        };
        for ((x, y, w, h), color) in tiles.into_iter().zip([WOOD, SAND, Color::rgb([0x3b, 0x48, 0x54]), Color::rgb([0x4a, 0x55, 0x41])]) {
            s.fill(x, y, w, h, 8.0, color);
        }
    }),
];
