//! Flaw's sheets. Each has exactly one part that is wrong, and the rest holds up: the tables add, the other clauses
//! are ordinary ones, the bars have the height they claim.

use crate::games::flaw::{Chart, Item, Look, Part, Row, Sheet};
use Look::{Action, Check, Field, Label, Line, Quiet, Text, Title};

const fn text(q: &'static str, head: (&'static str, &'static str), lines: &'static [(&'static str, &'static str)], flaw: usize, why: (&'static str, &'static str)) -> Item {
    Item { q, sheet: Sheet::Text { head, lines }, flaw, why }
}

const fn table(q: &'static str, head: (&'static str, &'static str), rows: &'static [Row], flaw: usize, why: (&'static str, &'static str)) -> Item {
    Item { q, sheet: Sheet::Table { head, rows }, flaw, why }
}

const fn chart(q: &'static str, chart: Chart, flaw: usize, why: (&'static str, &'static str)) -> Item {
    Item { q, sheet: Sheet::Chart(chart), flaw, why }
}

const fn screen(q: &'static str, parts: &'static [Part], flaw: usize, why: (&'static str, &'static str)) -> Item {
    Item { q, sheet: Sheet::Screen(parts), flaw, why }
}

/// A row, and a row with a line over it.
const fn r(label: &'static str, value: &'static str) -> Row {
    Row { label, value, sum: false }
}

const fn sum(label: &'static str, value: &'static str) -> Row {
    Row { label, value, sum: true }
}

/// A part across the screen's column, and one of a given width.
const fn p(look: Look, y: f32, h: f32, text: &'static str) -> Part {
    Part { look, at: (92.0, y, 320.0, h), text }
}

const fn half(look: Look, right: bool, y: f32, h: f32, text: &'static str) -> Part {
    Part { look, at: (if right { 258.0 } else { 92.0 }, y, 154.0, h), text }
}

pub const ITEMS: &[Item] = &[
    // Contracts.
    text("You are the supplier. Which clause costs you?", ("Supply agreement", "9. Liability"), &[
        ("9.1", "The Supplier repairs or replaces defective goods within 30 days of notice."),
        ("9.2", "The Supplier's total liability is limited to 100% of the contract price."),
        ("9.3", "Neither party is liable for lost profit or indirect loss."),
        ("9.4", "The Supplier indemnifies the Buyer against all claims arising from use of the goods. Clauses 9.2 and 9.3 do not apply to this indemnity."),
        ("9.5", "Claims are made in writing within 24 months of delivery."),
    ], 3, ("The last sentence removes your cap.", "Limit 9.4 to damage you caused, and put it back under the cap in 9.2.")),
    text("You are the supplier. Which clause costs you?", ("Supply agreement", "4. Delivery"), &[
        ("4.1", "The goods are delivered within 14 weeks of the first payment."),
        ("4.2", "The date moves by the days the Buyer needs for approvals."),
        ("4.3", "For each day of delay the Supplier pays 0.5% of the contract price."),
        ("4.4", "Strikes, floods and closed borders stop the clock while they last."),
        ("4.5", "The Buyer checks the goods on arrival and signs the delivery note."),
    ], 2, ("The daily penalty has no ceiling.", "After 200 days it eats the whole price. Ask for a cap, often 5% to 10%.")),
    text("You buy this software. Which clause is the trap?", ("Subscription terms", "2. Term"), &[
        ("2.1", "The subscription starts on signing and runs for 24 months."),
        ("2.2", "The fee is 400 EUR a month, paid quarterly in advance."),
        ("2.3", "Support answers within one working day."),
        ("2.4", "It renews for a further 24 months unless cancelled in writing at least six months before the end."),
        ("2.5", "Data can be exported at any time in a common format."),
    ], 3, ("One missed date costs 9,600 EUR.", "The notice is due a year and a half in. Ask for monthly renewal after the first term.")),
    text("You are the client. Which clause costs you?", ("Service agreement", "5. Fees"), &[
        ("5.1", "The monthly fee is 2,500 EUR plus VAT."),
        ("5.2", "Each January the fee rises by inflation or by 8%, whichever is higher."),
        ("5.3", "Work outside the scope is quoted first and starts after approval."),
        ("5.4", "Invoices are due within 30 days."),
        ("5.5", "Travel is charged at cost, with receipts."),
    ], 1, ("The fee grows 8% even with no inflation.", "That is 47% more after five years. Tie it to the index alone, with an upper limit.")),
    text("You hire this agency. Which clause costs you?", ("Design agreement", "6. Rights"), &[
        ("6.1", "The Agency delivers three concepts and two rounds of changes."),
        ("6.2", "On full payment the Client receives the rights to the final design."),
        ("6.3", "Source files stay with the Agency, and later changes are made only by the Agency at its hourly rate."),
        ("6.4", "The Agency may show the work in its portfolio after launch."),
        ("6.5", "Fonts and photos are licensed in the Client's name."),
    ], 2, ("You own the picture, not the file behind it.", "Every later change has one possible seller. Ask for the source files on final payment.")),
    text("You are the maker. Which clause costs you?", ("Distribution agreement", "3. Territory"), &[
        ("3.1", "The Distributor is the only seller in Austria for five years."),
        ("3.2", "The Maker passes every enquiry from Austria to the Distributor."),
        ("3.3", "The Distributor orders as needed; no minimum quantity applies."),
        ("3.4", "The Distributor pays for its own local advertising."),
        ("3.5", "Price changes are announced 60 days ahead."),
    ], 2, ("They can sell nothing and still block the country.", "Tie exclusivity to a yearly minimum, and let it lapse when that is missed.")),
    text("You are buying a house. Which step is the risk?", ("Purchase contract", "7. Payment"), &[
        ("7.1", "30% of the price is due on signing."),
        ("7.2", "60% is due before production starts."),
        ("7.3", "10% is due on handover, after the joint inspection."),
        ("7.4", "Late payments carry interest at the legal rate."),
        ("7.5", "The price is fixed until handover."),
    ], 1, ("You have paid 90% before anything exists.", "Pay for finished stages instead: the frame, the shell, the interior, the handover.")),
    text("You are the client. Which clause is the trap?", ("Service agreement", "8. Ending"), &[
        ("8.1", "The agreement runs for 36 months."),
        ("8.2", "Either party may end it early with 30 days' notice."),
        ("8.3", "If the Client ends it early, the fees for the remaining months fall due at once."),
        ("8.4", "The Provider hands over all documents within 14 days."),
        ("8.5", "Confidentiality continues for two years afterwards."),
    ], 2, ("You may leave, but you pay as if you stayed.", "8.3 takes back what 8.2 gives. Ask for a fixed leaving fee, or none after the first year.")),
    text("You receive these goods. Which clause is the trap?", ("General terms", "10. Acceptance"), &[
        ("10.1", "The goods travel at the Seller's risk until they are unloaded."),
        ("10.2", "The goods count as accepted unless defects are reported within 24 hours of unloading."),
        ("10.3", "Accepted defects are repaired or the goods replaced."),
        ("10.4", "The Seller covers the cost of returning faulty goods."),
        ("10.5", "The goods stay the Seller's property until paid in full."),
    ], 1, ("One day is too short to find a defect.", "Many faults show only in use. Ask for 14 days, and a separate rule for hidden defects.")),
    text("You share your plans. Which clause is the hole?", ("Confidentiality agreement", "4. Duties"), &[
        ("4.1", "Confidential information is anything marked so, or clearly secret by its nature."),
        ("4.2", "The Recipient uses it only to judge a possible cooperation."),
        ("4.3", "The Recipient may pass it on to partners and advisers as it sees fit."),
        ("4.4", "Copies are destroyed on request."),
        ("4.5", "The duties last three years."),
    ], 2, ("The secret may go to anyone they call a partner.", "Allow only people who need it and who are bound by the same duties.")),
    text("You rent this office. Which clause costs you?", ("Lease", "12. Upkeep"), &[
        ("12.1", "The Tenant keeps the rooms clean and reports damage at once."),
        ("12.2", "The Tenant pays for small repairs of up to 150 EUR each."),
        ("12.3", "The Landlord has the heating serviced every year."),
        ("12.4", "The Tenant carries all other repairs, including the roof, the facade and the pipes."),
        ("12.5", "On moving out the rooms are left swept and empty."),
    ], 3, ("You pay to renew a building you do not own.", "One roof can cost more than a year's rent. The structure belongs on the Landlord's side.")),
    text("You pay this sales agent. Which clause costs you?", ("Agency agreement", "5. Commission"), &[
        ("5.1", "The Agent receives 5% of the net value of each order."),
        ("5.2", "Commission falls due when the customer signs, and is not returned if the order is cancelled."),
        ("5.3", "Orders need the Company's written confirmation."),
        ("5.4", "The Agent pays their own travel."),
        ("5.5", "The Agent sends a list of open talks each month."),
    ], 1, ("You pay for signatures, not for sales.", "Pay when the customer's money arrives, and in parts if the customer pays in parts.")),
    text("You buy a heat pump. Which line is the catch?", ("Guarantee", "1. Cover"), &[
        ("1.1", "The compressor is covered for seven years, all other parts for two."),
        ("1.2", "Cover starts on the day of installation."),
        ("1.3", "Cover ends if a service by the maker's own partner is missed by more than 14 days."),
        ("1.4", "Parts and labour are included."),
        ("1.5", "The guarantee moves with the unit to a new owner."),
    ], 2, ("A late appointment cancels seven years of cover.", "Ask for any qualified technician, and for a reminder before the cover can end.")),
    text("You are a small supplier. Which clause hurts?", ("Framework agreement", "15. Disputes"), &[
        ("15.1", "The parties first try to settle a dispute in talks within 30 days."),
        ("15.2", "After that, arbitration in Singapore decides, and each side carries its own costs."),
        ("15.3", "The agreement is governed by Romanian law."),
        ("15.4", "Orders already placed are carried out during a dispute."),
        ("15.5", "Changes to the agreement need both signatures."),
    ], 1, ("Being right would cost more than the claim.", "With costs not repaid, small sums can never be claimed. Ask for a court near one of you.")),
    // Claims.
    text("Which claim proves nothing?", ("Brochure", "Prefab house"), &[
        ("1", "Walls with a U-value of 0.15 W/m²K."),
        ("2", "Up to 70% lower heating bills."),
        ("3", "Delivered within 14 weeks, or we pay 500 EUR per late week."),
        ("4", "Airtightness is measured in every house, and you get the report."),
        ("5", "Five years of guarantee on the structure."),
    ], 1, ("\"Up to\" includes zero, and nothing is compared.", "Lower than what? Ask for the yearly use in kWh of a house that stands.")),
    text("Which line makes the result worthless?", ("Survey", "93% would recommend us"), &[
        ("1", "We asked 400 people and 310 answered."),
        ("2", "The question: would you recommend us to a friend?"),
        ("3", "We asked customers who renewed their contract this year."),
        ("4", "Answers were anonymous."),
        ("5", "The survey ran for two weeks in May."),
    ], 2, ("The unhappy customers had already left.", "Only the ones who stayed were asked. Ask those who cancelled too.")),
    text("Which line does the report itself disprove?", ("Agency report", "November"), &[
        ("1", "Views rose from 2.4 to 3.4 million."),
        ("2", "The price per 1,000 views fell from 8 to 6 EUR."),
        ("3", "Leads went from 60 to 48."),
        ("4", "The budget grew from 19,200 to 20,400 EUR."),
        ("5", "November was the best month so far."),
    ], 4, ("You paid more and got fewer leads.", "A lead went from 320 to 425 EUR. Views are the agency's number; leads are yours.")),
    text("Which line should worry an investor?", ("Pitch", "Booking software"), &[
        ("1", "Twelve salons pay 90 EUR a month."),
        ("2", "None has left in the last eight months."),
        ("3", "A new salon is set up in one afternoon."),
        ("4", "The market is 4 billion EUR, and we only need 1% of it."),
        ("5", "We ask for 80,000 EUR to hire a second salesperson."),
    ], 3, ("1% of a big number is not a plan.", "It would take 37,000 salons. How they win the next hundred is the answer to look for.")),
    text("Which line makes this price open-ended?", ("Quote", "Wood panels, 200 m²"), &[
        ("1", "84 EUR per m², plus VAT."),
        ("2", "Delivery to the site is included."),
        ("3", "The quote is valid for 14 days."),
        ("4", "Energy and material surcharges on the day of delivery apply."),
        ("5", "Payment is due 30 days after the invoice."),
    ], 3, ("The price is set after you have ordered.", "A surcharge with no limit makes the 84 EUR a guess. Ask for a fixed price or a ceiling.")),
    text("Which line spoils this test?", ("Experiment", "Button, version A or B"), &[
        ("1", "Visitors were split at random, half and half."),
        ("2", "Both versions ran on the same days."),
        ("3", "An order counted once per visitor."),
        ("4", "We stopped on day three, as soon as B was ahead by 12 orders to 9."),
        ("5", "Nothing else on the page changed."),
    ], 3, ("They stopped when they liked the score.", "12 against 9 is chance. Fix the number of orders before you start, then look once.")),
    text("Which line makes the comparison unfair?", ("Case study", "Toy shop, new website"), &[
        ("1", "Sales per day rose by 35% after the launch."),
        ("2", "The number of visitors was counted by the same tool."),
        ("3", "We compared September with December."),
        ("4", "Prices stayed the same."),
        ("5", "No extra money went into ads."),
    ], 2, ("December sells toys without a new website.", "Compare with last December, or run the old and the new page side by side.")),
    text("Which line cannot be true?", ("Project update", "Order 1184"), &[
        ("1", "The order was placed on 2 March."),
        ("2", "Production takes ten working days."),
        ("3", "Transport takes three working days."),
        ("4", "Delivery is planned for 12 March."),
        ("5", "The balance is due on delivery."),
    ], 3, ("Thirteen working days do not fit into ten days.", "The earliest date is two and a half weeks after 2 March. Ask which step they cut.")),
    // Tables.
    table("Which row is wrong?", ("One home, EUR", "Unit economics"), &[
        r("Selling price, 19% VAT included", "119,000"), r("Revenue", "119,000"), r("Materials", "−46,000"), r("Labour", "−17,000"), r("Transport", "−5,000"), sum("Gross profit", "51,000"), r("Gross margin", "43%"),
    ], 1, ("VAT is not revenue.", "119,000 ÷ 1.19 = 100,000. Gross profit is 32,000 and the margin 32%, not 43%.")),
    table("Which row is wrong?", ("Kitchen, EUR without VAT", "Calculation"), &[
        r("Cost of material", "6,000"), r("Cost of labour", "2,000"), r("Total cost", "8,000"), r("Selling price", "10,000"), sum("Profit", "2,000"), r("Margin", "25%"),
    ], 5, ("Margin is measured on the price.", "2,000 ÷ 10,000 is 20%. The 25% is the markup on cost, which always looks better.")),
    table("Which row is wrong?", ("Site costs, EUR", "March"), &[
        r("Materials", "42,000"), r("Labour", "18,500"), r("Transport", "4,500"), r("Crane", "3,000"), sum("Total", "65,000"), r("Budget", "70,000"),
    ], 4, ("The crane is missing from the total.", "The four rows make 68,000. A total that skips the last row is a common sheet error.")),
    table("Which row does not belong here?", ("Income, EUR", "October"), &[
        r("Homes handed over", "160,000"), r("Repairs and service", "8,000"), r("Deposits for homes built next year", "60,000"), r("Rent for the show home", "2,000"), sum("Income", "230,000"),
    ], 2, ("A deposit is a debt until you deliver.", "October earned 170,000. Counting deposits makes the months before building look rich.")),
    table("Which row is wrong?", ("Ad test, EUR", "Two weeks"), &[
        r("Spent on ads", "10,000"), r("Sales from the ads", "30,000"), r("Return on ad spend", "3.0"), r("Gross margin", "25%"), r("Gross profit on those sales", "7,500"), sum("Result after ads", "+20,000"),
    ], 5, ("Sales are not profit.", "7,500 of profit less 10,000 of ads is a loss of 2,500. At 25% margin you need a return of 4.")),
    table("Which row is wrong?", ("Order page", "Before and after"), &[
        r("Visitors before", "10,000"), r("Orders before", "200"), r("Visitors after", "10,000"), r("Orders after", "300"), sum("Order rate before", "2%"), r("Order rate after", "3%"), r("Growth in orders", "1%"),
    ], 6, ("2% to 3% is one point, but half as much again.", "300 against 200 orders is 50% more. Always ask: percent, or percentage points?")),
    table("Which row is wrong?", ("Chair, EUR", "Sale"), &[
        r("List price", "1,000"), r("Sale: 20% off", "−200"), r("Price in the sale", "800"), r("Newsletter code: 10% off", "−100"), sum("You pay", "700"),
    ], 3, ("The second discount counts from 800.", "10% of 800 is 80, so you pay 720. Two discounts are never their sum.")),
    table("Which row is wrong?", ("Two shops, EUR", "Average order"), &[
        r("Shop A: 100 orders of 50", "5,000"), r("Shop B: 900 orders of 20", "18,000"), sum("All orders", "1,000"), r("All sales", "23,000"), r("Average order", "35"),
    ], 4, ("That is the average of two averages.", "23,000 ÷ 1,000 is 23. Shop B has nine times the orders, so it weighs nine times more.")),
    table("Which row is wrong?", ("Cash, EUR", "Runway"), &[
        r("Cash in the bank", "240,000"), r("Income a month", "30,000"), r("Costs a month", "50,000"), sum("Cash lost a month", "20,000"), r("Months until it is gone", "8"),
    ], 4, ("It was divided by the income.", "240,000 ÷ 20,000 is 12 months. Only the gap between costs and income uses up cash.")),
    table("Which row is wrong?", ("Print shop, EUR", "Break-even"), &[
        r("Fixed costs a year", "60,000"), r("Price per job", "200"), r("Material per job", "140"), sum("Left over per job", "60"), r("Jobs to break even", "300"),
    ], 4, ("It was divided by the price.", "Each job leaves 60, not 200: 60,000 ÷ 60 is 1,000 jobs. That is more than three times the work.")),
    table("Which row is wrong?", ("Sales, EUR", "Three years"), &[
        r("2023", "400,000"), r("2024", "500,000"), r("2025", "400,000"), sum("Change in 2024", "+25%"), r("Change in 2025", "−25%"), r("Change over both years", "0%"),
    ], 4, ("The way down starts from a larger number.", "100,000 less from 500,000 is −20%. To make good a fall of 20% you need to grow 25%.")),
    table("Which row is wrong?", ("Leads, May", "Funnel"), &[
        r("Leads", "500"), r("Good fit", "200"), r("Offers sent", "100"), r("Contracts signed", "10"), sum("Good fit to offer", "50%"), r("Offer to contract", "10%"), r("Lead to contract", "10%"),
    ], 6, ("10 of 500 is 2%.", "The last step was reported as the whole way. Plan on 50 leads for a contract, not 10.")),
    table("Which row is wrong?", ("House for sale", "Per square metre"), &[
        r("Built area", "120 m²"), r("Living area", "100 m²"), r("Price", "150,000 EUR"), sum("Price per m² built", "1,250 EUR"), r("Price per m² to live in", "1,250 EUR"),
    ], 4, ("The walls were sold as living space.", "150,000 ÷ 100 is 1,500 EUR. Compare homes by the same area, or the thicker walls lose.")),
    table("Which row is wrong?", ("Loan, EUR", "First month"), &[
        r("Amount", "100,000"), r("Interest a year", "6%"), r("Monthly payment", "1,110"), sum("Interest in month one", "6,000"), r("Loan length", "10 years"),
    ], 3, ("That is a year of interest, not a month.", "6% ÷ 12 is 0.5%: 500 EUR. The other 610 of the first payment pays the loan back.")),
    // Charts.
    chart("What makes this chart lie?", Chart { title: "New ads beat old ads", axis: &["3.7", "3.9", "4.1"], bars: &[("Old ads", "3.9", 0.5), ("New ads", "4.1", 1.0)], foot: "Return on ad spend, 7 days, 10,000 EUR each" }, 1,
        ("The axis starts at 3.7, not at 0.", "The bar is twice as tall, the result is 5% better: 4.1 against 3.9.")),
    chart("What makes this chart lie?", Chart { title: "Orders by week", axis: &["0", "20", "40"], bars: &[("Week 1", "20", 0.5), ("Week 2", "24", 0.6), ("Week 3", "28", 1.0)], foot: "Orders from the website, returns not counted" }, 4,
        ("The last bar is drawn at 40.", "28 of 40 is 70% of the height. Read the figure first, then check the bar against the axis.")),
    chart("What makes the comparison unfair?", Chart { title: "Sales per campaign, EUR", axis: &["0", "10k", "20k"], bars: &[("Spring", "12k", 0.6), ("Autumn", "18k", 0.9)], foot: "Spring: sales within 7 days. Autumn: within 28" }, 4,
        ("Autumn had four times as long to sell.", "Count both campaigns over the same number of days before you call a winner.")),
    chart("What does the chart not support?", Chart { title: "Video doubled our leads", axis: &["0", "50", "100", "150"], bars: &[("Photos", "100", 0.667), ("Video", "130", 0.867)], foot: "Leads per month, same budget, same audience" }, 0,
        ("130 is 30% more than 100, not double.", "The bars are honest and the title is not. Read the title last.")),
    chart("Which part explains the fall?", Chart { title: "Leads by month", axis: &["0", "50", "100"], bars: &[("Sep", "84", 0.84), ("Oct", "90", 0.9), ("Nov", "88", 0.88), ("Dec", "27", 0.27)], foot: "Website and phone, exported on 9 December" }, 6,
        ("December is nine days old.", "27 leads in nine days is a pace of about 93, the best month of the four.")),
    chart("What is missing from this comparison?", Chart { title: "Leads per campaign", axis: &["0", "100", "200", "300"], bars: &[("Campaign A", "100", 0.333), ("Campaign B", "240", 0.8)], foot: "Budget: 5,000 EUR for A, 20,000 EUR for B" }, 4,
        ("B spent four times as much.", "A lead cost 50 EUR in A and 83 EUR in B. Compare the price of a lead, not the pile.")),
    chart("What makes this score weak?", Chart { title: "Average rating out of 5", axis: &["0", "1", "2", "3", "4", "5"], bars: &[("Old model", "4.5", 0.9), ("New model", "4.8", 0.96)], foot: "Old: 1,240 reviews. New: 6 reviews" }, 4,
        ("Six reviews say almost nothing.", "One unhappy buyer would pull 4.8 down to about 4.3. Wait for a few dozen.")),
    chart("Which part hides a gap?", Chart { title: "Visitors a day", axis: &["0", "200", "400"], bars: &[("2021", "100", 0.25), ("2022", "150", 0.375), ("2023", "200", 0.5), ("2026", "350", 0.875)], foot: "Yearly average, same counting tool" }, 5,
        ("Three years hide in one step.", "It grew by 50 a year before and by 50 a year since. Even spacing makes it look like a jump.")),
    chart("What hides how far apart they are?", Chart { title: "Downloads a month", axis: &["10", "100", "1,000", "10,000"], bars: &[("App A", "1,000", 0.667), ("App B", "10,000", 1.0)], foot: "Both stores added up, October" }, 1,
        ("Each step of the axis is ten times the last.", "B has ten times the downloads of A, and its bar is only half as tall again.")),
    // Screens.
    screen("What is broken in this form?", &[
        p(Title, 14.0, 30.0, "Delivery address"), p(Label, 48.0, 22.0, "Street"), p(Field, 72.0, 36.0, "Lindenweg 12"), p(Label, 110.0, 22.0, "Postcode"), p(Field, 152.0, 36.0, "80331"), p(Label, 200.0, 22.0, "Phone"), p(Field, 224.0, 36.0, "+49"),
    ], 3, ("\"Postcode\" sits on the wrong field.", "It is 2 pt under the street and 20 pt over its own box. A label belongs to what it is closest to.")),
    screen("Which part tricks the visitor?", &[
        p(Title, 18.0, 30.0, "Create your account"), p(Label, 56.0, 22.0, "Email"), p(Field, 80.0, 36.0, "ana@example.com"), p(Check(false), 128.0, 28.0, "I have read the terms"), p(Check(true), 162.0, 28.0, "Share my data with 214 partners"), p(Action, 206.0, 40.0, "Create account"), p(Quiet, 250.0, 32.0, "I have an account"),
    ], 4, ("The box is ticked before you decide.", "In the EU a box ticked in advance is not consent. Leave it empty.")),
    screen("Which button will people get wrong?", &[
        p(Title, 50.0, 30.0, "Cancel your order?"), p(Text, 84.0, 24.0, "The table ships on Thursday."), p(Line, 116.0, 30.0, "Oak table|1,290 EUR"), half(Action, false, 170.0, 40.0, "OK"), half(Quiet, true, 170.0, 40.0, "Cancel"),
    ], 4, ("\"Cancel\" could mean either thing.", "Name what happens: \"Cancel order\" and \"Keep order\". Nobody has to read the question twice.")),
    screen("Which line did the buyer not choose?", &[
        p(Title, 16.0, 30.0, "Your order"), p(Line, 54.0, 30.0, "Oak table|1,290 EUR"), p(Line, 88.0, 30.0, "Delivery|49 EUR"), p(Line, 122.0, 30.0, "Protection plan, 3 years|89 EUR"), p(Line, 160.0, 30.0, "Total, VAT included|1,428 EUR"), p(Action, 206.0, 40.0, "Pay 1,428 EUR"), p(Quiet, 250.0, 32.0, "Back to the shop"),
    ], 3, ("The plan was slipped into the basket.", "EU law bans extras added in advance. Offer it, and let the buyer choose.")),
    screen("Which part leaves people stuck?", &[
        p(Title, 16.0, 30.0, "Choose a password"), p(Label, 54.0, 22.0, "Email"), p(Field, 78.0, 36.0, "ana@example.com"), p(Label, 122.0, 22.0, "Password"), p(Field, 146.0, 36.0, "••••••••"), p(Text, 186.0, 24.0, "This password is not valid."), p(Action, 224.0, 40.0, "Continue"),
    ], 5, ("It says no, but not why.", "\"Use at least 12 characters\" ends the guessing. Better still, show the rule before they type.")),
    screen("Which field will be filled in wrong?", &[
        p(Title, 14.0, 30.0, "Book the delivery"), p(Label, 48.0, 22.0, "City"), p(Field, 72.0, 36.0, "Vienna"), p(Label, 114.0, 22.0, "Date"), p(Field, 138.0, 36.0, "03/04/2027"), p(Label, 180.0, 22.0, "Floor"), p(Field, 204.0, 36.0, "2"), p(Action, 246.0, 34.0, "Book"),
    ], 4, ("3 April or 4 March?", "Half the world reads it the other way round. Write the month as a word: 3 April 2027.")),
    screen("Which setting will people get wrong?", &[
        p(Title, 24.0, 30.0, "Notifications"), p(Check(true), 66.0, 28.0, "Email me about my orders"), p(Check(false), 104.0, 28.0, "Email me about new products"), p(Check(true), 142.0, 28.0, "Do not turn off delivery alerts"), p(Check(false), 180.0, 28.0, "Send a weekly summary"), p(Action, 228.0, 40.0, "Save"),
    ], 3, ("Ticked means not off, which means on.", "Say what a tick turns on: \"Send me delivery alerts\".")),
    screen("This shop sells to families. What is wrong?", &[
        p(Title, 24.0, 30.0, "Garden house, 18 m²"), p(Text, 58.0, 24.0, "Delivered and set up in one day"), p(Line, 92.0, 30.0, "Price without VAT|14,900 EUR"), p(Line, 126.0, 30.0, "Delivery within 100 km|included"), p(Line, 160.0, 30.0, "Ready in|6 weeks"), p(Action, 208.0, 40.0, "Order"),
    ], 2, ("A family pays the VAT too.", "In the EU, prices for consumers must include it. At 19% this one is 17,731 EUR.")),
    screen("Which part costs you trust?", &[
        p(Title, 44.0, 30.0, "Your plan ends on 30 June"), p(Text, 78.0, 24.0, "Renew now and keep your 214 projects."), p(Line, 110.0, 30.0, "One year|99 EUR"), p(Action, 160.0, 40.0, "Renew for 99 EUR"), p(Quiet, 206.0, 36.0, "No thanks, I like losing my work"),
    ], 4, ("The way out insults the reader.", "\"Not now\" is enough. Shaming wins a click and loses the next renewal.")),
];
