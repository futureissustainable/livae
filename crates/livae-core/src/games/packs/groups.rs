//! Groups boards. Each board lists its four groups from the plainest to the trickiest; most boards hold words that
//! look at home in two groups (TESLA the unit beside the carmakers, MERCURY the metal beside the planets), and only
//! one way of sorting all sixteen works.

use crate::games::groups::{Board, Group};

const fn g(title: &'static str, words: [&'static str; 4]) -> Group {
    Group { title, words }
}

pub const BOARDS: &[Board] = &[
    [
        g("Rivers of Europe", ["DANUBE", "RHINE", "LOIRE", "ELBE"]),
        g("Noble gases", ["NEON", "ARGON", "XENON", "KRYPTON"]),
        g("Carmakers", ["FORD", "DACIA", "SKODA", "VOLVO"]),
        g("SI units named after people", ["OHM", "WATT", "NEWTON", "TESLA"]),
    ],
    [
        g("Planets", ["JUPITER", "VENUS", "SATURN", "NEPTUNE"]),
        g("Metals", ["MERCURY", "IRON", "COPPER", "NICKEL"]),
        g("Crewed NASA programmes", ["APOLLO", "GEMINI", "ARTEMIS", "SKYLAB"]),
        g("Spacecraft named after astronomers", ["GALILEO", "CASSINI", "KEPLER", "HUBBLE"]),
    ],
    [
        g("Islands of Indonesia", ["JAVA", "BALI", "SUMATRA", "LOMBOK"]),
        g("Gemstones", ["RUBY", "OPAL", "TOPAZ", "GARNET"]),
        g("Snakes", ["PYTHON", "COBRA", "VIPER", "MAMBA"]),
        g("Programming languages", ["SWIFT", "KOTLIN", "SCALA", "HASKELL"]),
    ],
    [
        g("Rocks", ["GRANITE", "BASALT", "SLATE", "MARBLE"]),
        g("Market moves", ["RALLY", "SLUMP", "REBOUND", "CRASH"]),
        g("Units of weight", ["OUNCE", "STONE", "CARAT", "TONNE"]),
        g("Currencies", ["RAND", "REAL", "WON", "POUND"]),
    ],
    [
        g("Rivers", ["NILE", "CONGO", "YANGTZE", "MEKONG"]),
        g("Fruits", ["MANGO", "PEACH", "LEMON", "CHERRY"]),
        g("Tech giants", ["APPLE", "ORACLE", "AMAZON", "NVIDIA"]),
        g("Tellers of the future", ["SEER", "SIBYL", "AUGUR", "PROPHET"]),
    ],
    [
        g("Temperature scales", ["CELSIUS", "KELVIN", "RANKINE", "FAHRENHEIT"]),
        g("Steel stock", ["ROD", "SHEET", "PLATE", "BEAM"]),
        g("Units of pressure", ["BAR", "TORR", "PSI", "ATM"]),
        g("Languages named after people", ["ADA", "PASCAL", "ERLANG", "OCCAM"]),
    ],
    [
        g("Capitals on the Danube", ["VIENNA", "BUDAPEST", "BELGRADE", "BRATISLAVA"]),
        g("Capitals, but not the largest city", ["CANBERRA", "OTTAWA", "ANKARA", "BERN"]),
        g("Largest city, but not the capital", ["SYDNEY", "TORONTO", "ISTANBUL", "ZURICH"]),
        g("Former capitals", ["BONN", "KYOTO", "RIO", "NANJING"]),
    ],
    [
        g("Elements named after the sky", ["URANIUM", "NEPTUNIUM", "PLUTONIUM", "HELIUM"]),
        g("Elements named after places", ["FRANCIUM", "GERMANIUM", "POLONIUM", "AMERICIUM"]),
        g("Elements named after scientists", ["CURIUM", "BOHRIUM", "FERMIUM", "NOBELIUM"]),
        g("Elements named after myths", ["TITANIUM", "THORIUM", "VANADIUM", "PROMETHIUM"]),
    ],
    [
        g("Parts of a tree", ["ROOT", "LEAF", "BRANCH", "TRUNK"]),
        g("Web browsers", ["SAFARI", "OPERA", "EDGE", "BRAVE"]),
        g("Git commands", ["MERGE", "COMMIT", "PUSH", "CLONE"]),
        g("Graph theory", ["NODE", "VERTEX", "PATH", "CYCLE"]),
    ],
    [
        g("River landforms", ["MEANDER", "OXBOW", "ESTUARY", "RAPIDS"]),
        g("Bond terms", ["COUPON", "YIELD", "MATURITY", "DURATION"]),
        g("Portfolio measures", ["ALPHA", "BETA", "SHARPE", "DRAWDOWN"]),
        g("The option Greeks", ["DELTA", "GAMMA", "THETA", "VEGA"]),
    ],
    [
        g("English words from Japanese", ["TSUNAMI", "TYCOON", "EMOJI", "HONCHO"]),
        g("English words from Hindi", ["SHAMPOO", "JUNGLE", "BUNGALOW", "PYJAMAS"]),
        g("English words from Arabic", ["ALGEBRA", "ALCOHOL", "TARIFF", "MAGAZINE"]),
        g("English words from Dutch", ["YACHT", "COOKIE", "BOSS", "EASEL"]),
    ],
    [
        g("In a spreadsheet", ["COLUMN", "ROW", "CELL", "FORMULA"]),
        g("In a bank", ["VAULT", "TELLER", "COUNTER", "SAFE"]),
        g("Kinds of bridge", ["ARCH", "TRUSS", "CANTILEVER", "SUSPENSION"]),
        g("In a cathedral", ["DOME", "BUTTRESS", "SPIRE", "NAVE"]),
    ],
    [
        g("Great Lakes", ["SUPERIOR", "HURON", "MICHIGAN", "ONTARIO"]),
        g("Seas", ["BALTIC", "AEGEAN", "CASPIAN", "CORAL"]),
        g("Straits", ["BOSPORUS", "HORMUZ", "MALACCA", "BERING"]),
        g("Canals", ["SUEZ", "KIEL", "ERIE", "CORINTH"]),
    ],
    [
        g("Keyboard keys", ["SHIFT", "ENTER", "TAB", "ESCAPE"]),
        g("Sides of a CSS box", ["TOP", "BOTTOM", "LEFT", "RIGHT"]),
        g("Bosons", ["PHOTON", "GLUON", "HIGGS", "GRAVITON"]),
        g("Quarks", ["UP", "DOWN", "CHARM", "STRANGE"]),
    ],
    [
        g("Economists", ["KEYNES", "HAYEK", "RICARDO", "MALTHUS"]),
        g("Thinkers on evolution", ["DARWIN", "WALLACE", "LAMARCK", "HUXLEY"]),
        g("Quantum pioneers", ["BOHR", "DIRAC", "PAULI", "PLANCK"]),
        g("Units outside the SI, after people", ["GAUSS", "CURIE", "ANGSTROM", "DALTON"]),
    ],
    [
        g("Units of data", ["BIT", "BYTE", "NIBBLE", "WORD"]),
        g("Code keywords", ["WHILE", "IF", "ELSE", "RETURN"]),
        g("Logic gates", ["AND", "OR", "NOR", "XOR"]),
        g("Coordinating conjunctions", ["FOR", "BUT", "YET", "SO"]),
    ],
    [
        g("Constellations", ["ORION", "LYRA", "CYGNUS", "DRACO"]),
        g("Rockets", ["ARIANE", "SOYUZ", "FALCON", "SATURN"]),
        g("Moons of Jupiter", ["IO", "EUROPA", "GANYMEDE", "CALLISTO"]),
        g("Moons of Saturn", ["TITAN", "ENCELADUS", "MIMAS", "RHEA"]),
    ],
    [
        g("Precious metals", ["GOLD", "SILVER", "PLATINUM", "PALLADIUM"]),
        g("Ages of prehistory", ["STONE", "COPPER", "BRONZE", "IRON"]),
        g("Alloys", ["BRASS", "STEEL", "PEWTER", "SOLDER"]),
        g("In stainless steel", ["CHROMIUM", "NICKEL", "CARBON", "MANGANESE"]),
    ],
    [
        g("Island countries", ["MALTA", "CUBA", "FIJI", "ICELAND"]),
        g("Landlocked countries", ["CHAD", "MALI", "NEPAL", "BOLIVIA"]),
        g("Countries on the equator", ["KENYA", "ECUADOR", "GABON", "UGANDA"]),
        g("Countries with one neighbour", ["PORTUGAL", "GAMBIA", "QATAR", "LESOTHO"]),
    ],
    [
        g("Parts of a flower", ["STEM", "PETAL", "SEPAL", "STAMEN"]),
        g("Birds of prey", ["EAGLE", "OSPREY", "KITE", "HARRIER"]),
        g("Creatures of finance", ["BULL", "BEAR", "HAWK", "DOVE"]),
        g("Startup words", ["UNICORN", "PIVOT", "RUNWAY", "SEED"]),
    ],
    [
        g("Conic sections", ["ELLIPSE", "PARABOLA", "HYPERBOLA", "CIRCLE"]),
        g("Figures of speech", ["HYPERBOLE", "METAPHOR", "IRONY", "SIMILE"]),
        g("Spans of geological time", ["ERA", "EPOCH", "EON", "AGE"]),
        g("Punctuation", ["COMMA", "COLON", "PERIOD", "ELLIPSIS"]),
    ],
    [
        g("Renewable energy", ["WIND", "SOLAR", "TIDAL", "GEOTHERMAL"]),
        g("Fuels", ["PETROL", "KEROSENE", "METHANOL", "HYDROGEN"]),
        g("Kinds of gear", ["SPUR", "HELICAL", "BEVEL", "WORM"]),
        g("Engine cycles", ["OTTO", "DIESEL", "STIRLING", "BRAYTON"]),
    ],
    [
        g("Volcanoes", ["ETNA", "FUJI", "VESUVIUS", "KRAKATOA"]),
        g("Mountain ranges", ["ANDES", "URALS", "PYRENEES", "TATRAS"]),
        g("The Seven Summits", ["EVEREST", "DENALI", "ELBRUS", "ACONCAGUA"]),
        g("Reference books", ["ATLAS", "LEXICON", "ALMANAC", "THESAURUS"]),
    ],
    [
        g("Freight", ["PALLET", "CRATE", "DRUM", "CONTAINER"]),
        g("Data structures", ["STACK", "QUEUE", "TREE", "GRAPH"]),
        g("Sorting algorithms", ["BUBBLE", "INSERTION", "QUICK", "HEAP"]),
        g("Kubernetes", ["POD", "CLUSTER", "INGRESS", "HELM"]),
    ],
    [
        g("States of matter", ["SOLID", "LIQUID", "GAS", "PLASMA"]),
        g("Inside an atom", ["PROTON", "NEUTRON", "ELECTRON", "ORBITAL"]),
        g("Parts of a cell", ["NUCLEUS", "RIBOSOME", "VACUOLE", "GOLGI"]),
        g("In the blood", ["PLATELET", "SERUM", "ANTIBODY", "FIBRIN"]),
    ],
    [
        g("Taxes", ["VAT", "EXCISE", "LEVY", "DUTY"]),
        g("On a balance sheet", ["ASSET", "LIABILITY", "EQUITY", "RESERVE"]),
        g("Chemistry basics", ["ELEMENT", "MIXTURE", "SOLUTION", "ISOTOPE"]),
        g("Kinds of interest", ["SIMPLE", "COMPOUND", "FIXED", "VARIABLE"]),
    ],
    [
        g("Greek letters", ["OMICRON", "LAMBDA", "SIGMA", "OMEGA"]),
        g("Prefixes for the large", ["KILO", "MEGA", "GIGA", "TERA"]),
        g("Prefixes for the small", ["MILLI", "MICRO", "NANO", "PICO"]),
        g("Binary prefixes", ["KIBI", "MEBI", "GIBI", "TEBI"]),
    ],
    [
        g("Parts of the eye", ["IRIS", "PUPIL", "RETINA", "CORNEA"]),
        g("Seas named after colours", ["RED", "BLACK", "YELLOW", "WHITE"]),
        g("Bands of the spectrum", ["RADIO", "MICROWAVE", "INFRARED", "X-RAY"]),
        g("Colours of noise", ["PINK", "BROWN", "GREY", "BLUE"]),
    ],
    [
        g("Solid shapes", ["CUBE", "CONE", "SPHERE", "PRISM"]),
        g("Places online", ["WIKI", "BLOG", "FEED", "THREAD"]),
        g("Roman buildings", ["AQUEDUCT", "COLOSSEUM", "PANTHEON", "FORUM"]),
        g("Ancient wonders", ["PYRAMID", "COLOSSUS", "MAUSOLEUM", "LIGHTHOUSE"]),
    ],
    [
        g("The business cycle", ["BOOM", "BUST", "RECOVERY", "TROUGH"]),
        g("Market structures", ["MONOPOLY", "OLIGOPOLY", "DUOPOLY", "CARTEL"]),
        g("Kinds of company", ["LIMITED", "LISTED", "STARTUP", "HOLDING"]),
        g("Kinds of goods in economics", ["PUBLIC", "PRIVATE", "CLUB", "COMMON"]),
    ],
    [
        g("Statistics", ["MEAN", "MEDIAN", "MODE", "VARIANCE"]),
        g("Angles", ["ACUTE", "OBTUSE", "RIGHT", "REFLEX"]),
        g("Kinds of number", ["NATURAL", "INTEGER", "RATIONAL", "COMPLEX"]),
        g("Accents", ["GRAVE", "CIRCUMFLEX", "TILDE", "UMLAUT"]),
    ],
    [
        g("Parts of a wheel", ["SPOKE", "RIM", "TYRE", "AXLE"]),
        g("Ways across water", ["TUNNEL", "FERRY", "CAUSEWAY", "FORD"]),
        g("In a fuse box", ["FUSE", "RELAY", "BREAKER", "BUSBAR"]),
        g("Network devices", ["ROUTER", "SWITCH", "BRIDGE", "HUB"]),
    ],
    [
        g("Diseases with a vaccine", ["POLIO", "MEASLES", "TETANUS", "RABIES"]),
        g("Plastics", ["PVC", "NYLON", "TEFLON", "ACRYLIC"]),
        g("Hormones", ["INSULIN", "CORTISOL", "ADRENALINE", "MELATONIN"]),
        g("Medical scans", ["MRI", "CT", "ULTRASOUND", "PET"]),
    ],
    [
        g("Founders of the EEC in 1957", ["FRANCE", "ITALY", "BELGIUM", "LUXEMBOURG"]),
        g("Joined the EU in 2004", ["MALTA", "CYPRUS", "ESTONIA", "SLOVENIA"]),
        g("EU members outside the euro", ["SWEDEN", "POLAND", "HUNGARY", "CZECHIA"]),
        g("Use the euro outside the EU", ["MONACO", "KOSOVO", "ANDORRA", "MONTENEGRO"]),
    ],
    [
        g("Parts of an aircraft", ["WING", "RUDDER", "FLAP", "FUSELAGE"]),
        g("Palindromes", ["LEVEL", "CIVIC", "KAYAK", "ROTOR"]),
        g("Acronyms that became words", ["RADAR", "LASER", "SCUBA", "SONAR"]),
        g("Words from people's names", ["SANDWICH", "BOYCOTT", "SILHOUETTE", "CARDIGAN"]),
    ],
    [
        g("Fasteners", ["BOLT", "SCREW", "RIVET", "NAIL"]),
        g("In a concrete mix", ["CEMENT", "SAND", "GRAVEL", "WATER"]),
        g("Insulation", ["CELLULOSE", "HEMP", "CORK", "WOOL"]),
        g("Wood joints", ["DOVETAIL", "MORTISE", "MITRE", "BISCUIT"]),
    ],
    [
        g("Circuit components", ["RESISTOR", "CAPACITOR", "INDUCTOR", "DIODE"]),
        g("Electrical quantities", ["VOLTAGE", "CURRENT", "CHARGE", "POWER"]),
        g("At the command line", ["SHELL", "PROMPT", "KERNEL", "PIPE"]),
        g("Parts of a battery", ["ANODE", "CATHODE", "SEPARATOR", "TERMINAL"]),
    ],
    [
        g("In a map's key", ["LEGEND", "SCALE", "COMPASS", "CONTOUR"]),
        g("Lines on a globe", ["EQUATOR", "MERIDIAN", "TROPIC", "PARALLEL"]),
        g("Kinds of circuit", ["SERIES", "SHORT", "OPEN", "CLOSED"]),
        g("Map projections", ["MERCATOR", "ROBINSON", "PETERS", "MOLLWEIDE"]),
    ],
    [
        g("Fractions", ["HALF", "THIRD", "FIFTH", "TENTH"]),
        g("American coins", ["DIME", "PENNY", "DOLLAR", "QUARTER"]),
        g("Currencies the euro replaced", ["MARK", "LIRA", "PESETA", "DRACHMA"]),
        g("Currencies still in use in the EU", ["KRONA", "ZLOTY", "FORINT", "LEU"]),
    ],
    [
        g("Spinning storms", ["HURRICANE", "TYPHOON", "CYCLONE", "TORNADO"]),
        g("Clouds", ["CIRRUS", "CUMULUS", "STRATUS", "NIMBUS"]),
        g("Named winds", ["MISTRAL", "SIROCCO", "MONSOON", "CHINOOK"]),
        g("Plate tectonics", ["FAULT", "RIFT", "TRENCH", "SUBDUCTION"]),
    ],
];
