//! Digits: the sums that come up on a live call. Somebody asks, half a minute runs, and you type what you would say
//! out loud: within 2% counts. The figures are dealt anew each time, so there is nothing to learn by heart but the
//! way there, which the reveal shows.

use super::sharp::Answer;
use super::{grouped, Rng};

/// How far off still counts.
pub const TOLERANCE: f64 = 0.02;
/// Points for an answer, plus one for each second left.
const RIGHT: i32 = 30;
/// Longest answer that can be typed.
const ROOM: usize = 7;

/// One question with its figures.
#[derive(Clone, Debug, PartialEq)]
pub struct Sum {
    /// What the other side says.
    pub say: &'static str,
    pub facts: Vec<(&'static str, String)>,
    pub answer: f64,
    pub unit: &'static str,
    /// The way there in your head, step by step.
    pub steps: Vec<String>,
}

fn eur(v: f64) -> String {
    format!("{} EUR", grouped(v.round() as u64))
}

/// Without a useless ".0": 8, 28.4, 2.25.
fn plain(v: f64) -> String {
    let text = if v >= 1000.0 { return grouped(v.round() as u64) } else { format!("{:.*}", if v < 10.0 { 2 } else { 1 }, v) };
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
}

fn percent(v: f64) -> String {
    format!("{}%", plain(v))
}

/// `from` to `to` in steps of `step`.
fn pick(d: &mut Rng, from: u32, to: u32, step: u32) -> f64 {
    (from + step * d.below(((to - from) / step + 1) as usize) as u32) as f64
}

fn one(d: &mut Rng, of: &[f64]) -> f64 {
    of[d.below(of.len())]
}

type Kind = (&'static str, fn(&mut Rng) -> Sum);

const KINDS: &[Kind] = &[
    ("vat-out", |d| {
        let (price, vat) = (pick(d, 24, 180, 3) * 1000.0, one(d, &[19.0, 20.0, 21.0, 25.0]));
        Sum { say: "\u{201C}And what is that without VAT?\u{201D}", facts: vec![("Price", eur(price)), ("VAT inside", percent(vat))], answer: price / (1.0 + vat / 100.0), unit: "EUR",
            steps: vec![format!("Divide by {}, do not take {} off", 1.0 + vat / 100.0, percent(vat)), format!("{}k ÷ {} = {}k", plain(price / 1000.0), 1.0 + vat / 100.0, plain(price / 1000.0 / (1.0 + vat / 100.0)))] }
    }),
    ("vat-in", |d| {
        let (price, vat) = (pick(d, 22, 160, 2) * 1000.0, one(d, &[19.0, 20.0, 21.0, 25.0]));
        Sum { say: "\u{201C}What do I pay in the end, with VAT?\u{201D}", facts: vec![("Net price", eur(price)), ("VAT", percent(vat))], answer: price * (1.0 + vat / 100.0), unit: "EUR",
            steps: vec![format!("10% is {}, so {} is {}", plain(price / 10.0), percent(vat), plain(price * vat / 100.0)), format!("Add it: {}", plain(price * (1.0 + vat / 100.0)))] }
    }),
    ("margin-after-discount", |d| {
        let (price, margin, off) = (pick(d, 40, 160, 10) * 1000.0, pick(d, 24, 44, 2), one(d, &[4.0, 5.0, 8.0, 10.0]));
        Sum { say: "\u{201C}Take a bit off and I sign today.\u{201D} What margin is left?", facts: vec![("Price", eur(price)), ("Margin now", percent(margin)), ("Discount", percent(off))], answer: (margin - off) / (100.0 - off) * 100.0, unit: "%",
            steps: vec![format!("Of 100, {} profit is left", plain(margin - off)), format!("{} ÷ {} = {}", plain(margin - off), plain(100.0 - off), percent((margin - off) / (100.0 - off) * 100.0))] }
    }),
    ("per-m2", |d| {
        let (area, rate) = (pick(d, 36, 140, 4), pick(d, 1200, 2400, 25));
        Sum { say: "\u{201C}What does that make per square metre?\u{201D}", facts: vec![("Price", eur(area * rate)), ("Area", format!("{} m²", plain(area)))], answer: rate, unit: "EUR/m²",
            steps: vec![format!("{} × 1,000 = {}", plain(area), plain(area * 1000.0)), format!("The rest, {}, is {} more per m²", plain(area * rate - area * 1000.0), plain(rate - 1000.0))] }
    }),
    ("payback", |d| {
        let (years, saves) = (pick(d, 5, 14, 1), pick(d, 300, 1200, 50));
        Sum { say: "\u{201C}When has the better insulation paid for itself?\u{201D}", facts: vec![("Extra cost", eur(years * saves)), ("Saves a year", eur(saves))], answer: years, unit: "years",
            steps: vec!["Cost ÷ saving a year".into(), format!("{} ÷ {} = {}", plain(years * saves), plain(saves), plain(years))] }
    }),
    ("cost-per-customer", |d| {
        let (leads, rate, each) = (pick(d, 40, 200, 20), one(d, &[5.0, 10.0, 15.0]), pick(d, 400, 2400, 100));
        let buyers = leads * rate / 100.0;
        Sum { say: "\u{201C}What did one customer cost us in ads?\u{201D}", facts: vec![("Ads", eur(buyers * each)), ("Leads", plain(leads)), ("Leads that buy", percent(rate))], answer: each, unit: "EUR",
            steps: vec![format!("{} of {} = {} customers", percent(rate), plain(leads), plain(buyers)), format!("{} ÷ {} = {}", plain(buyers * each), plain(buyers), plain(each))] }
    }),
    ("roas", |d| {
        let (spend, back) = (pick(d, 4, 30, 2) * 1000.0, pick(d, 22, 68, 2) / 10.0);
        Sum { say: "\u{201C}What is the return on ad spend?\u{201D}", facts: vec![("Ads", eur(spend)), ("Sales from them", eur(spend * back))], answer: back, unit: "times",
            steps: vec!["Sales ÷ ads".into(), format!("{} ÷ {} = {}", plain(spend * back / 1000.0), plain(spend / 1000.0), plain(back))] }
    }),
    ("break-even-roas", |d| {
        let margin = one(d, &[16.0, 20.0, 25.0, 30.0, 32.0, 35.0, 40.0, 45.0, 60.0]);
        let spend = pick(d, 5, 20, 1) * 1000.0;
        Sum { say: "\u{201C}From what return do the ads stop losing money?\u{201D}", facts: vec![("Gross margin", percent(margin)), ("Ads", eur(spend))], answer: 100.0 / margin, unit: "times",
            steps: vec!["1 ÷ margin, whatever you spend".into(), format!("100 ÷ {} = {}", plain(margin), plain(100.0 / margin))] }
    }),
    ("profit-after-ads", |d| {
        let (spend, back, margin) = (pick(d, 2, 12, 1) * 1000.0, pick(d, 4, 8, 1), one(d, &[30.0, 40.0, 50.0]));
        Sum { say: "\u{201C}Sales look great. What did we earn after the ads?\u{201D}", facts: vec![("Ads", eur(spend)), ("Return", format!("{} times", plain(back))), ("Gross margin", percent(margin))], answer: spend * back * margin / 100.0 - spend, unit: "EUR",
            steps: vec![format!("Sales {}, of that {} = {}", plain(spend * back), percent(margin), plain(spend * back * margin / 100.0)), format!("Less {} = {}", plain(spend), plain(spend * back * margin / 100.0 - spend))] }
    }),
    ("markup-to-margin", |d| {
        let (cost, up) = (pick(d, 20, 90, 5) * 100.0, one(d, &[20.0, 25.0, 30.0, 40.0, 50.0, 60.0, 80.0]));
        Sum { say: "\u{201C}We put a markup on cost.\u{201D} What margin is that?", facts: vec![("Cost", eur(cost)), ("Markup", percent(up))], answer: up / (100.0 + up) * 100.0, unit: "%",
            steps: vec![format!("Cost 100 sells for {}", plain(100.0 + up)), format!("{} ÷ {} = {}", plain(up), plain(100.0 + up), percent(up / (100.0 + up) * 100.0))] }
    }),
    ("price-for-margin", |d| {
        let (cost, margin) = (pick(d, 12, 90, 3) * 1000.0, one(d, &[20.0, 25.0, 30.0, 35.0, 40.0]));
        Sum { say: "\u{201C}What must it sell for to keep our margin?\u{201D}", facts: vec![("Cost", eur(cost)), ("Margin we want", percent(margin))], answer: cost / (1.0 - margin / 100.0), unit: "EUR",
            steps: vec![format!("The cost is {} of the price", percent(100.0 - margin)), format!("{} ÷ {} = {}", plain(cost), (100.0 - margin) / 100.0, plain(cost / (1.0 - margin / 100.0)))] }
    }),
    ("before-discount", |d| {
        let (full, off) = (pick(d, 12, 80, 4) * 100.0, one(d, &[10.0, 15.0, 20.0, 25.0, 30.0]));
        Sum { say: "\u{201C}What did it cost before the sale?\u{201D}", facts: vec![("Sale price", eur(full * (1.0 - off / 100.0))), ("Discount", percent(off))], answer: full, unit: "EUR",
            steps: vec![format!("You see {} of the old price", percent(100.0 - off)), format!("{} ÷ {} = {}", plain(full * (1.0 - off / 100.0)), (100.0 - off) / 100.0, plain(full))] }
    }),
    ("volume-for-discount", |d| {
        let (margin, off) = (one(d, &[25.0, 30.0, 35.0, 40.0, 50.0]), one(d, &[5.0, 10.0, 15.0]));
        Sum { say: "\u{201C}Cheaper, but we sell more.\u{201D} How much more for the same profit?", facts: vec![("Margin now", percent(margin)), ("Discount", percent(off))], answer: (margin / (margin - off) - 1.0) * 100.0, unit: "% more",
            steps: vec![format!("Profit per sale: {} becomes {}", plain(margin), plain(margin - off)), format!("{} ÷ {} = {}", plain(off), plain(margin - off), percent(off / (margin - off) * 100.0))] }
    }),
    ("supplier-rise", |d| {
        let (price, share, up) = (pick(d, 40, 120, 10) * 1000.0, one(d, &[30.0, 40.0, 50.0, 60.0]), one(d, &[10.0, 15.0, 20.0, 25.0]));
        Sum { say: "\u{201C}Our timber gets more expensive.\u{201D} What does it cost us per home?", facts: vec![("Price of a home", eur(price)), ("Timber, share of it", percent(share)), ("Timber rises by", percent(up))], answer: price * share * up / 1e4, unit: "EUR",
            steps: vec![format!("{} of {} = {} of the price", percent(up), percent(share), percent(share * up / 100.0)), format!("That is {}", plain(price * share * up / 1e4))] }
    }),
    ("compound", |d| {
        let (start, rate, years) = (pick(d, 10, 50, 5) * 1000.0, one(d, &[4.0, 5.0, 6.0, 8.0, 10.0]), pick(d, 3, 5, 1));
        Sum { say: "\u{201C}What is it worth if we leave it in?\u{201D}", facts: vec![("Today", eur(start)), ("Growth a year", percent(rate)), ("Years", plain(years))], answer: start * (1.0 + rate / 100.0).powf(years), unit: "EUR",
            steps: vec![format!("{} × {} = {}, and a bit for growth on growth", plain(years), percent(rate), percent(years * rate)), format!("In all {}: {}", percent(((1.0 + rate / 100.0).powf(years) - 1.0) * 100.0), plain(start * (1.0 + rate / 100.0).powf(years)))] }
    }),
    ("doubling", |d| {
        let rate = one(d, &[4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0]);
        let now = pick(d, 200, 900, 50) * 1000.0;
        Sum { say: "\u{201C}At this pace, when have we doubled?\u{201D}", facts: vec![("Sales now", eur(now)), ("Growth a year", percent(rate))], answer: 2f64.ln() / (1.0 + rate / 100.0).ln(), unit: "years",
            steps: vec!["72 ÷ growth, whatever the size".into(), format!("72 ÷ {} = {}", plain(rate), plain(72.0 / rate))] }
    }),
    ("growth-a-year", |d| {
        let (start, rate) = (pick(d, 2, 8, 1) * 100_000.0, one(d, &[10.0, 15.0, 20.0, 25.0, 30.0, 40.0]));
        Sum { say: "\u{201C}How fast did you grow, per year?\u{201D}", facts: vec![("Two years ago", eur(start)), ("Now", eur(start * (1.0 + rate / 100.0).powi(2)))], answer: rate, unit: "% a year",
            steps: vec![format!("Now ÷ then = {}", plain((1.0 + rate / 100.0).powi(2))), format!("What times itself is that? {}", 1.0 + rate / 100.0)] }
    }),
    ("yearly-churn", |d| {
        let rate = one(d, &[2.0, 3.0, 4.0, 5.0]);
        let now = pick(d, 200, 900, 100);
        Sum { say: "\u{201C}A few leave each month.\u{201D} How many are still here in a year?", facts: vec![("Customers", plain(now)), ("Leave each month", percent(rate))], answer: (now * (1.0 - rate / 100.0).powi(12)).round(), unit: "customers",
            steps: vec![format!("{} twelve times over: {} stay", percent(100.0 - rate), percent((1.0 - rate / 100.0).powi(12) * 100.0)), format!("Of {}: {}", plain(now), plain((now * (1.0 - rate / 100.0).powi(12)).round()))] }
    }),
    ("late-penalty", |d| {
        let (price, rate, days) = (pick(d, 40, 160, 10) * 1000.0, one(d, &[0.1, 0.2, 0.3, 0.5]), pick(d, 10, 40, 5));
        Sum { say: "\u{201C}You are late. What do you owe us?\u{201D}", facts: vec![("Contract price", eur(price)), ("Penalty a day", percent(rate)), ("Days late", plain(days))], answer: price * rate / 100.0 * days, unit: "EUR",
            steps: vec![format!("{} × {} = {}", plain(days), percent(rate), percent(days * rate)), format!("Of {}: {}", plain(price), plain(price * rate / 100.0 * days))] }
    }),
    ("loan-month", |d| {
        let (sum, rate) = (pick(d, 60, 300, 20) * 1000.0, one(d, &[3.0, 4.0, 6.0, 7.2, 9.0]));
        Sum { say: "\u{201C}What is the interest in the first month?\u{201D}", facts: vec![("Loan", eur(sum)), ("Interest a year", percent(rate))], answer: sum * rate / 1200.0, unit: "EUR",
            steps: vec![format!("{} ÷ 12 = {} a month", percent(rate), percent(rate / 12.0)), format!("Of {}: {}", plain(sum), plain(sum * rate / 1200.0))] }
    }),
    ("balance", |d| {
        let (net, vat, paid) = (pick(d, 20, 90, 5) * 1000.0, one(d, &[19.0, 20.0, 21.0]), one(d, &[30.0, 40.0, 50.0]));
        Sum { say: "\u{201C}So what is left to pay?\u{201D}", facts: vec![("Net price", eur(net)), ("VAT", percent(vat)), ("Paid, with VAT", percent(paid))], answer: net * (1.0 + vat / 100.0) * (1.0 - paid / 100.0), unit: "EUR",
            steps: vec![format!("With VAT: {}", plain(net * (1.0 + vat / 100.0))), format!("{} of that: {}", percent(100.0 - paid), plain(net * (1.0 + vat / 100.0) * (1.0 - paid / 100.0)))] }
    }),
    ("runway", |d| {
        let (months, gap, income) = (pick(d, 5, 18, 1), pick(d, 10, 40, 5) * 1000.0, pick(d, 20, 60, 10) * 1000.0);
        Sum { say: "\u{201C}How many months does the cash last?\u{201D}", facts: vec![("Cash", eur(months * gap)), ("Income a month", eur(income)), ("Costs a month", eur(income + gap))], answer: months, unit: "months",
            steps: vec![format!("Cash lost a month: {}", plain(gap)), format!("{} ÷ {} = {}", plain(months * gap), plain(gap), plain(months))] }
    }),
    ("break-even-units", |d| {
        let (units, left, cost) = (pick(d, 20, 120, 5), pick(d, 40, 200, 20), pick(d, 60, 300, 20));
        Sum { say: "\u{201C}How many must we sell to cover the fixed costs?\u{201D}", facts: vec![("Fixed costs", eur(units * left)), ("Price", eur(cost + left)), ("Cost of one", eur(cost))], answer: units, unit: "pieces",
            steps: vec![format!("Each leaves {}", plain(left)), format!("{} ÷ {} = {}", plain(units * left), plain(left), plain(units))] }
    }),
    ("view-to-sale", |d| {
        let (price, click, buy) = (one(d, &[4.0, 5.0, 8.0, 10.0]), one(d, &[1.0, 2.0]), one(d, &[2.0, 4.0, 5.0]));
        // 1,000 views, of which these many buy.
        let buyers = click * buy / 10.0;
        Sum { say: "\u{201C}So what does one sale cost us?\u{201D}", facts: vec![("1,000 views cost", eur(price)), ("Views that click", percent(click)), ("Clicks that buy", percent(buy))], answer: price / buyers, unit: "EUR",
            steps: vec![format!("1,000 views bring {} clicks, {} sales", plain(click * 10.0), plain(buyers)), format!("{} ÷ {} = {}", plain(price), plain(buyers), plain(price / buyers))] }
    }),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Digits {
    at: usize,
    sum: Sum,
    typed: String,
    left: u32,
    answer: Option<Answer>,
}

impl Digits {
    pub fn count() -> usize {
        KINDS.len()
    }

    pub fn new(at: usize, mut dice: Rng) -> Self {
        Self { at, sum: KINDS[at].1(&mut dice), typed: String::new(), left: 30, answer: None }
    }

    /// The kind of question, whatever its figures.
    pub fn kind(&self) -> &'static str {
        KINDS[self.at].0
    }

    pub fn sum(&self) -> &Sum {
        &self.sum
    }

    pub fn typed(&self) -> &str {
        &self.typed
    }

    pub fn answer(&self) -> Option<Answer> {
        self.answer
    }

    pub fn set_left(&mut self, seconds: u32) {
        self.left = seconds;
    }

    /// The exact answer, as it reads.
    pub fn exact(&self) -> String {
        match self.sum.unit {
            u if u.starts_with('%') => format!("{}{u}", plain(self.sum.answer)),
            u => format!("{} {u}", plain(self.sum.answer)),
        }
    }

    /// A figure, a point or a comma, or a "k" for thousands.
    pub fn press(&mut self, c: char) -> bool {
        let t = &self.typed;
        let fits = match c.to_ascii_lowercase() {
            '0'..='9' => true,
            '.' | ',' => !t.is_empty() && !t.ends_with(['.', ',']),
            'k' => t.ends_with(|c: char| c.is_ascii_digit()),
            _ => false,
        };
        let ok = self.answer.is_none() && fits && t.len() < ROOM && !t.ends_with('k');
        if ok {
            self.typed.push(c.to_ascii_lowercase());
        }
        ok
    }

    pub fn erase(&mut self) -> bool {
        self.answer.is_none() && self.typed.pop().is_some()
    }

    /// The typed number. A point or a comma parts thousands or decimals, as its writer means it ("65,546" and
    /// "28,4"): where both can be meant, the reading nearer the answer is taken, since they lie a thousandfold apart.
    fn value(&self) -> Option<f64> {
        let (digits, times) = match self.typed.strip_suffix('k') {
            Some(d) => (d, 1000.0),
            None => (self.typed.as_str(), 1.0),
        };
        let whole: Option<f64> = {
            let mut groups = digits.split(['.', ',']);
            let first = groups.next().unwrap_or("");
            let rest: Vec<&str> = groups.collect();
            (!rest.is_empty() && !first.is_empty() && first.len() <= 3 && rest.iter().all(|g| g.len() == 3)).then(|| digits.replace(['.', ','], "").parse().ok()).flatten()
        };
        let decimal: Option<f64> = digits.replace(',', ".").parse().ok();
        [decimal, whole].into_iter().flatten().map(|v| v * times).min_by(|a, b| self.off(*a).total_cmp(&self.off(*b)))
    }

    /// How far `v` is off, as a share of the answer.
    fn off(&self, v: f64) -> f64 {
        (v / self.sum.answer - 1.0).abs()
    }

    /// How far off the answer was, in percent; None with nothing typed.
    pub fn missed_by(&self) -> Option<f64> {
        self.value().map(|v| self.off(v) * 100.0)
    }

    /// Say it: the answer is locked.
    pub fn submit(&mut self) -> bool {
        let ready = self.answer.is_none() && self.value().is_some();
        if ready {
            self.time_up();
        }
        ready
    }

    /// What is typed when the clock runs out counts.
    pub fn time_up(&mut self) {
        if self.answer.is_none() {
            let ok = self.value().is_some_and(|v| self.off(v) <= TOLERANCE + 1e-9);
            self.answer = Some(Answer { ok, points: if ok { RIGHT + self.left as i32 } else { 0 }, sure: None });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn typed(g: &mut Digits, text: &str) {
        while g.erase() {}
        assert!(text.chars().all(|c| g.press(c)), "{text}");
    }

    #[test]
    fn every_kind_deals_sums_a_head_can_do() {
        assert_eq!(KINDS.iter().map(|k| k.0).collect::<HashSet<_>>().len(), KINDS.len());
        for (at, (name, _)) in KINDS.iter().enumerate() {
            let mut answers = HashSet::new();
            for n in 0..300 {
                let g = Digits::new(at, Rng::new(n));
                let s = g.sum();
                assert!(s.answer.is_finite() && s.answer >= 1.0 && s.answer < 1e6, "{name}: {}", s.answer);
                assert!((2..=3).contains(&s.facts.len()) && s.steps.len() == 2, "{name}");
                // The readout of the exact answer is itself a right answer, and so is the last step shown.
                let mut own = g.clone();
                typed(&mut own, plain(s.answer).as_str());
                assert!(own.submit() && own.answer().unwrap().ok, "{name}: {} for {}", own.typed(), s.answer);
                answers.insert(plain(s.answer));
            }
            assert!(answers.len() >= 4, "{name} always deals the same");
        }
    }

    #[test]
    fn the_last_step_ends_on_the_answer() {
        for (at, kind) in KINDS.iter().enumerate() {
            for n in 0..300 {
                let g = Digits::new(at, Rng::new(n));
                let last = g.sum().steps[1].replace([',', '%'], "").replace('k', "e3");
                let near = last.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == 'e')).filter_map(|t| t.trim_matches('.').parse::<f64>().ok());
                // Growth ends on the factor (1.2 for 20%), the others on the answer itself. The rule of 72 is a rule of thumb.
                let a = g.sum().answer;
                let ends = |v: f64| [a, 1.0 + a / 100.0].iter().any(|a| (v / a - 1.0).abs() < 0.032) || (kind.0 == "per-m2" && (v + 1000.0 - a).abs() < 1.0);
                assert!(near.clone().any(ends), "{}: {:?} for {a}", kind.0, g.sum().steps);
            }
        }
    }

    fn vat() -> Digits {
        let sum = Sum { say: "", facts: Vec::new(), answer: 78000.0 / 1.19, unit: "EUR", steps: Vec::new() };
        Digits { at: 0, sum, typed: String::new(), left: 17, answer: None }
    }

    #[test]
    fn numbers_read_the_way_they_are_meant() {
        for (text, ok) in [("65.5k", true), ("65,5k", true), ("65546", true), ("65,546", true), ("65.546", true), ("66k", true), ("67k", false), ("65.5", false), ("6.5546", false)] {
            let mut g = vat();
            typed(&mut g, text);
            assert!(g.submit());
            assert_eq!(g.answer().unwrap().ok, ok, "{text}");
        }
        let mut g = vat();
        assert!(!g.submit() && !g.press('k') && !g.press('.') && !g.press('x') && !g.erase());
        typed(&mut g, "65.5K");
        assert!(!g.press('1') && !g.press('k'), "nothing follows the k");
        assert!(g.submit() && !g.submit() && !g.press('1') && !g.erase());
        assert_eq!(g.answer(), Some(Answer { ok: true, points: 47, sure: None }));
        assert!((g.missed_by().unwrap() - 0.07).abs() < 0.01);
        assert_eq!(g.exact(), "65,546 EUR");
        // Out of time: what stands there counts, nothing does not.
        let (mut half, mut none) = (vat(), vat());
        typed(&mut half, "65k");
        half.set_left(0);
        half.time_up();
        none.time_up();
        assert_eq!((half.answer().map(|a| a.points), none.answer().map(|a| (a.ok, a.points)), none.missed_by()), (Some(30), Some((false, 0)), None));
    }
}
