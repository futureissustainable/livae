//! Dial's estimates: a year, a measure of the world or a figure from the economy, each with a ruler wide enough
//! that its ends do not give the answer away, and a line on what the number means.

use crate::games::dial::Prompt;
use crate::games::Topic::{self, *};

#[allow(clippy::too_many_arguments)] // one line per prompt reads best
const fn p(topic: Topic, q: &'static str, min: f64, max: f64, step: f64, major: f64, unit: &'static str, answer: f64, tol: f64, why: &'static str) -> Prompt {
    Prompt { topic, q, min, max, step, major, unit, answer, tol, why }
}

pub const PROMPTS: &[Prompt] = &[
    // Years.
    p(Technology, "In which year did Bell Labs first show a working transistor?", 1850.0, 2000.0, 1.0, 25.0, "", 1947.0, 30.0, "It replaced the vacuum tube. A modern phone chip holds about 20 billion of them."),
    p(Transport, "In which year did the Wright brothers first fly a powered aircraft?", 1750.0, 1950.0, 1.0, 50.0, "", 1903.0, 30.0, "The first flight covered 37 metres. Only 66 years later, people walked on the Moon."),
    p(Technology, "In which year did Gutenberg finish printing his Bible?", 1100.0, 1700.0, 5.0, 100.0, "", 1455.0, 90.0, "Within fifty years Europe's presses had printed millions of books. Before, each copy took a scribe months."),
    p(Economy, "In which year did Adam Smith publish The Wealth of Nations?", 1600.0, 1900.0, 1.0, 50.0, "", 1776.0, 50.0, "The same year as the American Declaration of Independence. Both argued for less control from above."),
    p(History, "In which year did the Berlin Wall fall?", 1940.0, 2020.0, 1.0, 20.0, "", 1989.0, 15.0, "It had stood for 28 years. The Soviet Union itself dissolved two years later."),
    p(Technology, "In which year did the first iPhone go on sale?", 1960.0, 2020.0, 1.0, 10.0, "", 2007.0, 10.0, "It had no app store for its first year. Within a decade phones carried about half of all web traffic."),
    p(Technology, "In which year did the World Wide Web open to the public?", 1950.0, 2010.0, 1.0, 10.0, "", 1991.0, 12.0, "The first site explained what the web was. Two years later CERN put the software in the public domain."),
    p(Transport, "In which year did the Suez Canal open?", 1750.0, 1950.0, 1.0, 50.0, "", 1869.0, 35.0, "It cut the sea route from London to Mumbai by more than 40%. Steamships quickly replaced sail on it."),
    p(Economy, "In which year did Wall Street crash, starting the Great Depression?", 1800.0, 2000.0, 1.0, 50.0, "", 1929.0, 25.0, "US output fell by more than a quarter, and by 1933 one worker in four was out of work."),
    p(Medicine, "In which year did Fleming discover penicillin?", 1800.0, 2000.0, 1.0, 50.0, "", 1928.0, 30.0, "It took until the 1940s to make it in quantity. Before it, a scratch could kill a healthy adult."),
    p(Physics, "In which year did Newton publish his laws of motion?", 1500.0, 1800.0, 1.0, 50.0, "", 1687.0, 50.0, "The same laws still fly spacecraft. Relativity only matters near light speed or strong gravity."),
    p(Space, "In which year did the first human orbit the Earth?", 1900.0, 2000.0, 1.0, 20.0, "", 1961.0, 15.0, "Gagarin's flight lasted 108 minutes. Eight years later two men stood on the Moon."),
    p(Economy, "In which year did euro notes and coins enter circulation?", 1960.0, 2020.0, 1.0, 10.0, "", 2002.0, 10.0, "Twelve countries swapped their cash at once. The euro had existed for accounts since 1999."),
    p(Science, "In which year did Darwin publish On the Origin of Species?", 1700.0, 1950.0, 1.0, 50.0, "", 1859.0, 40.0, "He had held the idea back for twenty years. The first printing sold out on the first day."),
    p(Economy, "In which year was the Bretton Woods monetary system agreed?", 1850.0, 2000.0, 1.0, 25.0, "", 1944.0, 20.0, "It fixed currencies to the dollar and the dollar to gold, until the US ended it in 1971."),
    p(Economy, "In which year did China join the World Trade Organization?", 1940.0, 2020.0, 1.0, 20.0, "", 2001.0, 12.0, "Within eight years China was the world's largest exporter of goods."),
    p(Technology, "In which year was the first email sent between two computers?", 1900.0, 2000.0, 1.0, 20.0, "", 1971.0, 12.0, "Ray Tomlinson picked the @ sign to separate the person from the machine. It stuck."),
    p(Economy, "In which year was the first block of Bitcoin mined?", 1970.0, 2020.0, 1.0, 10.0, "", 2009.0, 8.0, "Its first block quotes a newspaper headline about a bank bailout, a comment on why it was made."),
    // Measures of the world.
    p(Technology, "What wavelength of light do ASML's EUV machines use to print chips?", 0.0, 400.0, 0.5, 100.0, "nm", 13.5, 50.0, "Shorter light draws finer lines. Glass absorbs EUV, so the machine works with mirrors, in a vacuum."),
    p(Science, "What share of the air you breathe is nitrogen?", 0.0, 100.0, 1.0, 20.0, "%", 78.0, 20.0, "Oxygen is only 21%. Plants cannot use nitrogen from the air directly, which is why fertiliser matters."),
    p(Physics, "How cold is absolute zero, in degrees Celsius?", -400.0, 0.0, 1.0, 100.0, "°C", -273.0, 80.0, "Nothing can be colder: at that point atoms have no heat left to give up."),
    p(Space, "How far away is the Moon, in thousands of kilometres?", 0.0, 1000.0, 2.0, 200.0, "thousand km", 384.0, 150.0, "Light covers it in 1.3 seconds. All the other planets would fit side by side in that gap."),
    p(Space, "How many minutes does sunlight take to reach the Earth?", 0.0, 30.0, 0.1, 5.0, "min", 8.3, 5.0, "You see the Sun as it was eight minutes ago. Light from the next star takes over four years."),
    p(Space, "How old is the universe, in billions of years?", 0.0, 50.0, 0.1, 10.0, "billion years", 13.8, 6.0, "Measured from the oldest light in the sky. The Earth formed when the universe was two thirds this age."),
    p(Science, "How old is the Earth, in billions of years?", 0.0, 20.0, 0.1, 5.0, "billion years", 4.5, 3.0, "Dated from meteorites and the oldest minerals. Life appears in the rocks within the first billion years."),
    p(World, "What share of the Earth's surface is covered by water?", 0.0, 100.0, 1.0, 20.0, "%", 71.0, 20.0, "Yet only 2.5% of that water is fresh, and most of the fresh water is ice or deep underground."),
    p(World, "How long is the equator, in thousands of kilometres?", 0.0, 100.0, 1.0, 20.0, "thousand km", 40.0, 20.0, "The metre was first defined so that pole to equator is 10,000 km. The round number is no accident."),
    p(Physics, "How fast does sound travel in air at room temperature, in metres per second?", 0.0, 1000.0, 1.0, 200.0, "m/s", 343.0, 150.0, "About a kilometre every three seconds: count from lightning to thunder to judge the distance."),
    p(Space, "How high do GPS satellites orbit, in thousands of kilometres?", 0.0, 50.0, 0.1, 10.0, "thousand km", 20.2, 10.0, "At that height each one circles twice a day. Their clocks are corrected for relativity."),
    p(Space, "How high is a geostationary orbit, in thousands of kilometres?", 0.0, 100.0, 0.1, 20.0, "thousand km", 35.8, 18.0, "There a satellite turns with the Earth and hangs over one spot, so a fixed dish can point at it."),
    p(Science, "How many chemical elements are in the periodic table today?", 0.0, 200.0, 1.0, 50.0, "elements", 118.0, 40.0, "About 94 occur in nature. The rest were made in laboratories, and some last less than a second."),
    p(Industry, "At what temperature does iron melt, in degrees Celsius?", 0.0, 4000.0, 2.0, 1000.0, "°C", 1538.0, 500.0, "Reaching it took blast furnaces. Bronze melts near 950 °C, which is why the Bronze Age came first."),
    p(Medicine, "How many neurons are in a human brain, in billions?", 0.0, 500.0, 1.0, 100.0, "billion", 86.0, 80.0, "Each links to thousands of others. The brain runs all of it on about 20 watts."),
    p(Space, "How fast does the Space Station travel, in kilometres per second?", 0.0, 30.0, 0.1, 5.0, "km/s", 7.7, 5.0, "It circles the Earth every 90 minutes, so its crew sees about 16 sunrises a day."),
    p(Space, "What speed must a rocket reach to escape the Earth, in kilometres per second?", 0.0, 30.0, 0.1, 5.0, "km/s", 11.2, 5.0, "About 40,000 km/h. Even reaching orbit takes so much speed that over 85% of a rocket's launch mass is propellant."),
    p(Technology, "How many transistors were on Intel's first microprocessor, the 4004?", 0.0, 10000.0, 100.0, 2000.0, "transistors", 2300.0, 2000.0, "That was 1971. A current phone chip holds about ten million times as many."),
    p(Space, "How far is the nearest star beyond the Sun, in light-years?", 0.0, 20.0, 0.1, 5.0, "light-years", 4.2, 4.0, "Proxima Centauri. Voyager 1, leaving the Sun at 17 km/s, would need about 75,000 years to cover that distance."),
    p(Medicine, "How many bones are in an adult human body?", 0.0, 500.0, 1.0, 100.0, "bones", 206.0, 80.0, "A newborn has between 270 and 300, depending on how they are counted. Many fuse as the skeleton grows."),
    p(World, "How tilted is the Earth's axis, in degrees?", 0.0, 90.0, 0.1, 15.0, "°", 23.4, 15.0, "The tilt, not the distance from the Sun, causes the seasons."),
    p(Energy, "At how many hertz does mains electricity alternate in Europe?", 0.0, 200.0, 1.0, 50.0, "Hz", 50.0, 30.0, "North America chose 60. Every generator on a grid must spin in step with that beat."),
    p(World, "How tall is Mount Everest, in metres?", 5000.0, 10000.0, 1.0, 1000.0, "m", 8849.0, 800.0, "Aircraft cruise only a little higher. At the summit the air holds a third of the oxygen at sea level."),
    p(World, "What share of the world's people live in Asia?", 0.0, 100.0, 1.0, 20.0, "%", 59.0, 20.0, "China and India alone hold over a third of humanity. Europe holds less than a tenth."),
    // The economy.
    p(Economy, "How high did US inflation peak in 1980, year over year?", 0.0, 40.0, 0.1, 10.0, "%", 14.8, 8.0, "The central bank raised rates to about 20% to break it. It took two recessions."),
    p(Economy, "What share of US workers was unemployed at the worst of the Great Depression?", 0.0, 100.0, 1.0, 20.0, "%", 25.0, 15.0, "One in four, in 1933. There was no national unemployment insurance yet; it came in 1935."),
    p(Economy, "How many people lived on Earth in 1900, in billions?", 0.0, 10.0, 0.1, 2.0, "billion", 1.6, 2.0, "It took all of history to reach that. The next 125 years added more than six billion."),
    p(Economy, "In which year did the world's population pass eight billion?", 1940.0, 2040.0, 1.0, 20.0, "", 2022.0, 15.0, "Growth is slowing: the UN expects a peak of about ten billion in the 2080s."),
    p(Economy, "How many years does money take to double at 7% growth a year?", 0.0, 40.0, 0.1, 10.0, "years", 10.2, 8.0, "Divide 72 by the rate for a quick answer: about 10 years at 7%, and about 36 years at 2%."),
    p(Economy, "How long did a newborn live on average, worldwide, in 1900?", 0.0, 100.0, 1.0, 20.0, "years", 32.0, 20.0, "Mostly because so many children died young. Today the world average is about 73."),
    p(Economy, "What share of world trade, by volume, travels by sea?", 0.0, 100.0, 1.0, 20.0, "%", 80.0, 25.0, "A container ship moves a tonne of goods a kilometre for a tiny fraction of what a truck needs."),
    p(Economy, "What has the US stock market returned per year on average over the last century?", 0.0, 30.0, 0.5, 5.0, "%", 10.0, 6.0, "Before inflation; about 7% after it. At that pace money doubles roughly every ten years."),
    p(Economy, "How far did the Dow Jones fall on Black Monday in 1987?", 0.0, 100.0, 0.1, 20.0, "%", 22.6, 12.0, "Still the largest one-day percentage fall on record. Markets now pause trading automatically after steep drops."),
    p(Economy, "How many bitcoins can ever exist, in millions?", 0.0, 100.0, 1.0, 20.0, "million", 21.0, 20.0, "The cap is written into the code. New coins are issued half as fast every four years."),
    p(Economy, "How many member states does the European Union have?", 0.0, 100.0, 1.0, 20.0, "states", 27.0, 12.0, "It began with six founders in the 1950s. The United Kingdom is the only member state to have left."),
    p(Economy, "How many member states does the United Nations have?", 0.0, 300.0, 1.0, 50.0, "states", 193.0, 60.0, "It started with 51 in 1945. Most of the growth came as colonies became independent."),
];
