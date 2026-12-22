//! What the booth knows (`play.day.BoothEnv`): the papers on the desk, every
//! fact on them and which of them are wrong; and how the next traveler is
//! made (docs/traveler-creation.md, papers-on-desk.md, fact-values.md,
//! operations-and-fact-validity.md). As scripts/reference/booth.py. Since
//! milestone 5a1; nothing of it is shown yet.
//!
//! Not here yet: what is said, the answers' operations, the bulletin's and
//! the rulebook's own facts (`bulletin.rs`, `day_papers.rs`).

use std::collections::{HashMap, HashSet};

use crate::cyclers::{parse_int, FaceCycler, NameCycler};
use crate::days::DaysTable;
use crate::errors::{ErrorContext, ErrorDef, ErrorLib, ErrorMaker};
use crate::faces::FaceLib;
use crate::facts::FactLib;
use crate::gdate;
use crate::haxemap::StringMap;
use crate::pages::Gallery;
use crate::person::{contraband_types, lerp_scale, Person, PersonMaker};
use crate::rand::{make_shuffled, pick, Rand};
use crate::script::{parse_float, ScriptContext, Spec, StoryDay};
use crate::seeds;
use crate::settings::DATE_FORMATS;
use crate::tabtree::{self, Node};
use crate::values::{self, Name, Uppercaser, WordChanger};

/// The data files travelers are made from, read once.
pub struct World {
    pub lib: FactLib,
    pub days: DaysTable,
    pub errors: ErrorLib,
    pub faces: FaceLib,
    travelers: Node,
    contraband: Vec<String>,
    upper: Uppercaser,
    words: WordChanger,
}

impl World {
    pub fn read(gallery: &Gallery) -> Result<World, String> {
        let data = |name: &str| gallery.data.get(name).map(String::as_str).ok_or_else(|| format!("{name} is missing from the pack"));
        let upper = Uppercaser::parse(data("UpperCase.txt")?);
        let words = WordChanger::new(gallery.strings.get("env_typochars").map_or("", String::as_str), &upper);
        Ok(World {
            lib: FactLib::parse(data("Facts.xml")?),
            days: DaysTable::parse(data("Days.csv")?),
            errors: ErrorLib::parse(data("Errors.txt")?)?,
            faces: FaceLib::parse(data("Faces.xml")?),
            travelers: tabtree::parse(data("Travelers.txt")?)?,
            contraband: contraband_types(data("Bodies.xml")?),
            upper,
            words,
        })
    }

    /// New names for a run of the game, as on a first start.
    pub fn names(gallery: &Gallery, master: i32) -> Result<NameCycler, String> {
        let data = |name: &str| gallery.data.get(name).ok_or_else(|| format!("{name} is missing from the pack"));
        Ok(NameCycler::new(data("NamesM.txt")?, data("NamesF.txt")?, master))
    }
}

/// `data.FactValue`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Fact {
    /// What it is compared by.
    pub text: String,
    /// What is printed, when that differs.
    pub shown: Option<String>,
    pub date: Option<f64>,
    pub name: Option<Name>,
}

impl Fact {
    fn text(text: impl Into<String>) -> Fact {
        Fact { text: text.into(), ..Fact::default() }
    }

    fn shown(text: impl Into<String>, shown: impl Into<String>) -> Fact {
        Fact { text: text.into(), shown: Some(shown.into()), ..Fact::default() }
    }
}

/// `play.day.PaperInfo`: a paper on the desk.
#[derive(Debug, Clone, PartialEq)]
pub struct PaperInfo {
    pub id: String,
    pub index: u32,
    pub expiration: f64,
}

impl PaperInfo {
    /// `Money5` for the first, `Money5_1` for the next.
    pub fn id_with_index(&self) -> String {
        if self.index == 0 { self.id.clone() } else { format!("{}_{}", self.id, self.index) }
    }
}

/// A traveler, made.
#[derive(Debug, Clone)]
pub struct Traveler {
    pub spec: Spec,
    pub person: Person,
    /// The ids of the errors applied to them, in order.
    pub errors: Vec<String>,
}

impl Traveler {
    fn var(&self, name: &str) -> &str {
        self.spec.var(name).unwrap_or("")
    }
}

/// What a day's booth takes from the run of the game.
pub struct Run {
    pub faces: FaceCycler,
    pub names: NameCycler,
}

/// One day's booth.
pub struct BoothEnv<'a> {
    world: &'a World,
    gallery: &'a Gallery,
    pub day: StoryDay,
    story: HashMap<String, String>,
    today: f64,
    date_format: (&'static str, &'static str),
    pub rand: Rand,
    maker: ErrorMaker,
    pub traveler: Option<Traveler>,
    /// In the order they came.
    pub papers: Vec<PaperInfo>,
    pub facts: HashMap<String, Fact>,
    /// Wrong facts, in the order they became wrong.
    pub invalid: Vec<String>,
    /// Facts that only look wrong.
    pub confusing: HashSet<String>,
    pub bribe_money: i64,
}

impl<'a> BoothEnv<'a> {
    /// The booth at the start of a day.
    pub fn new(
        world: &'a World,
        gallery: &'a Gallery,
        day: u32,
        story_seed: i32,
        date_format: i32,
        story: HashMap<String, String>,
        run: &mut Run,
    ) -> Result<BoothEnv<'a>, String> {
        let story_day = StoryDay::new(&world.days, day, story_seed, &mut run.faces, &story);
        let (short, long, _) = DATE_FORMATS[usize::try_from(date_format).ok().filter(|&i| i < DATE_FORMATS.len()).unwrap_or(0)];
        let mut env = BoothEnv {
            world,
            gallery,
            day: story_day,
            today: gdate::DAY1 + (day as f64 - 1.0),
            date_format: (short, long),
            rand: seeds::booth(day as i32, story_seed),
            maker: ErrorMaker::default(),
            traveler: None,
            papers: Vec::new(),
            facts: HashMap::new(),
            invalid: Vec::new(),
            confusing: HashSet::new(),
            bribe_money: 0,
            story,
        };
        let mut papers: Vec<String> = ["Rules", "Transcript", "Bulletin"].map(String::from).to_vec();
        papers.extend(env.day.papers.clone());
        if let Some(kept) = env.story.get("Game/StayingPapers") {
            papers.extend(kept.split(';').filter(|p| !p.is_empty()).map(str::to_string));
        }
        for paper in papers {
            env.add_paper(&paper, run)?;
        }
        Ok(env)
    }

    // ---- facts

    /// A fact of the booth, the day or the story.
    pub fn fact(&self, path: &str) -> Option<Fact> {
        if path.starts_with("Day/") {
            self.day.facts.get(path).map(Fact::text)
        } else if path.starts_with("Game/") || path.starts_with("Night/") {
            self.story.get(path).map(Fact::text)
        } else {
            self.facts.get(path).cloned()
        }
    }

    fn set_fact(&mut self, path: &str, value: Fact) {
        if path.starts_with("Day/") {
            self.day.facts.insert(path.into(), value.text);
        } else if path.starts_with("Game/") || path.starts_with("Night/") {
            self.story.insert(path.into(), value.text);
        } else {
            self.facts.insert(path.into(), value);
        }
    }

    /// The wrong fact that makes the one at `path` wrong (itself, or one
    /// linked to it).
    pub fn wrong_because_of(&self, path: &str) -> Option<&str> {
        let nation = self.traveler.as_ref()?.var("nation");
        self.invalid.iter().map(String::as_str).find(|bad| {
            let value = self.facts.get(*bad).map_or("", |f| &f.text);
            *bad == path || self.world.lib.invalidates(bad, value, nation, path)
        })
    }

    /// `setFactInvalid`.
    fn make_wrong(&mut self, path: &str, run: &mut Run) -> Result<(), String> {
        if self.wrong_because_of(path).is_none() {
            let value = self.new_value(path, false, false, run)?;
            self.facts.insert(path.into(), value);
            self.invalid.push(path.into());
        }
        Ok(())
    }

    /// `setFactValid`.
    pub fn put_right(&mut self, path: &str, run: &mut Run) -> Result<(), String> {
        if self.wrong_because_of(path).is_none() || !self.facts.contains_key(path) {
            return Ok(());
        }
        if self.world.lib.fact(path).is_some_and(|f| f.editable) {
            let value = self.new_value(path, true, false, run)?;
            self.facts.insert(path.into(), value);
        }
        self.invalid.retain(|p| p != path);
        Ok(())
    }

    // ---- papers

    /// `addPaper`.
    pub fn add_paper(&mut self, id: &str, run: &mut Run) -> Result<(), String> {
        let world = self.world;
        let lib = &world.lib;
        let doc = lib.document(id);
        self.bribe_money += doc.map_or(0, |d| d.money);
        if doc.is_some_and(|d| d.multi) {
            let next = self.papers.iter().filter(|p| p.id == id).map(|p| p.index + 1).max().unwrap_or(0);
            self.papers.push(PaperInfo { id: id.into(), index: next, expiration: 0.0 });
        } else if !self.papers.iter().any(|p| p.id == id) {
            let months = self.traveler.as_ref().map_or(0.0, |t| parse_float(t.var("duration")));
            let expiration = lib.expiration(id, &mut self.rand, self.today, months);
            self.papers.push(PaperInfo { id: id.into(), index: 0, expiration });
            // In the table's walking order; values are made (and their draws)
            // even for facts that are there already and keep theirs.
            for def in lib.facts_in_walking_order(id) {
                let value = if def.value.text.is_empty() {
                    let right = self.wrong_because_of(&def.path).is_none();
                    self.new_value(&def.path, right, false, run)?
                } else {
                    Fact::shown(&def.value.text, &def.value.shown)
                };
                self.facts.entry(def.path.clone()).or_insert(value);
            }
        }
        for path in doc.map_or(&[][..], |d| &d.clears) {
            if self.confusing.contains(path) {
                self.put_right(path, run)?;
            }
        }
        Ok(())
    }

    fn remove_paper(&mut self, id_with_index: &str) {
        if let Some(at) = self.papers.iter().position(|p| p.id_with_index() == id_with_index) {
            let gone = self.papers.remove(at);
            self.bribe_money -= self.world.lib.document(&gone.id).map_or(0, |d| d.money);
        }
    }

    // ---- errors

    /// One line of an error. What it needs and named groups do nothing.
    fn apply_line(&mut self, line: &Node, run: &mut Run) -> Result<(), String> {
        let word = |i: usize| line.params.get(i).map_or("", String::as_str);
        match line.params[0].as_str() {
            "!" => match word(1).strip_prefix('~') {
                Some(path) => {
                    self.make_wrong(path, run)?;
                    let value = self.new_value(path, false, true, run)?;
                    self.set_fact(path, value);
                    self.confusing.insert(path.into());
                }
                None => self.make_wrong(word(1), run)?,
            },
            "^" => self.put_right(word(1), run)?,
            "=" => self.assign(word(1), word(2)),
            "+" => self.add_paper(word(1), run)?,
            "-" => self.remove_paper(word(1)),
            _ => {}
        }
        Ok(())
    }

    /// A fact set to a word, counted up or down (`++3`, `--1`), or copied
    /// from another fact (its path).
    fn assign(&mut self, path: &str, word: &str) {
        let value = if !word.contains('/') {
            let now = || self.fact(path).map_or(0, |f| parse_int(&f.text));
            Fact::text(match (word.strip_prefix("++"), word.strip_prefix("--")) {
                (Some(n), _) => (now() + parse_int(n)).to_string(),
                (_, Some(n)) => (now() - parse_int(n)).to_string(),
                _ => word.to_string(),
            })
        } else {
            let def = self.world.lib.fact(path);
            let prefix = def.map_or("", |d| &d.prefix);
            match self.fact(word) {
                None => Fact::text(word),
                Some(Fact { name: Some(name), .. }) => {
                    let text = prefix.to_string() + &name.formatted(def.and_then(|d| d.format.as_deref()));
                    Fact { text, name: Some(name), ..Fact::default() }
                }
                Some(f) => Fact::text(prefix.to_string() + &f.text),
            }
        };
        self.set_fact(path, value);
    }

    fn apply_error(&mut self, error: Option<&ErrorDef>, run: &mut Run) -> Result<(), String> {
        let Some(error) = error else { return Ok(()) };
        if let Some(t) = &mut self.traveler {
            t.errors.push(error.id.clone());
        }
        error.node.nodes.iter().try_for_each(|line| self.apply_line(line, run))
    }

    // ---- a traveler

    /// `makeNewTraveler`: the next one of the day, with their papers.
    pub fn next_traveler(&mut self, run: &mut Run) -> Result<(), String> {
        let world = self.world;
        let entry = self.day.next_entry()?;
        let mut script_rand = self.day.rand.clone();
        let scripts = ScriptContext { travelers: &world.travelers, lib: &world.lib, day_facts: &self.day.facts, story_facts: &self.story };
        let spec = scripts.spec(&entry, &mut script_rand)?;
        self.day.rand = script_rand;

        // What stays: the papers of the day and the game, and their facts.
        let stays = |id: &str| world.lib.document(id).is_some_and(|d| matches!(d.stay.as_deref(), Some("day" | "game")));
        self.facts.retain(|path, _| {
            let paper = path.split('/').next().unwrap_or("");
            stays(paper) && paper != "Transcript"
        });
        self.papers.retain(|p| stays(&p.id));
        self.invalid.clear();
        self.confusing.clear();
        self.traveler = None;

        let mut context = ErrorContext::new(&self.day.facts, &spec, self.day.confiscation.as_deref());
        let mut error = match spec.var("error") {
            Some(patterns) => self.maker.make(&world.errors, patterns, &context, &mut self.rand)?,
            None => None,
        };
        if let Some(own) = &spec.own_error {
            error = Some(ErrorDef::new(own.clone()));
        }
        let people = PersonMaker { gallery: self.gallery, faces: &world.faces, contraband: &world.contraband };
        let error_id = error.as_ref().map(|e| e.id.as_str());
        let person = people.make(&spec, error_id, &self.day, &mut self.rand, &mut run.faces, &mut run.names)?;
        if let Some(i) = person.criminal {
            self.day.criminals[i].used = true;
            error = person.error.as_ref().and_then(|id| world.errors.find(id)).cloned();
        } else if person.error.is_none() {
            error = None;
        }

        let papers = spec.papers.clone();
        self.traveler = Some(Traveler { spec: spec.clone(), person, errors: Vec::new() });
        for paper in ["Traveler", "Speech", "Booth"].into_iter().chain(papers.iter().map(String::as_str)) {
            self.add_paper(paper, run)?;
        }
        self.apply_error(error.as_ref(), run)?;
        let chances = (world.lib.speech_additional, world.lib.hidden_additional);
        let second = self.maker.additional(&world.errors, chances, &spec, error.as_ref(), &mut context, &mut self.rand)?;
        self.apply_error(second.as_ref(), run)?;
        for e in world.errors.always(&context)? {
            self.apply_error(Some(&e), run)?;
        }
        Ok(())
    }

    // ---- values

    fn dated(&self, date: f64) -> Fact {
        Fact { date: Some(date), ..Fact::text(gdate::format(date, self.date_format.1)) }
    }

    /// `makeFactValue`: the value of the fact at `path`, right or wrong
    /// (`confusing`: right, but looking wrong; only the gender is).
    fn new_value(&mut self, path: &str, right: bool, confusing: bool, run: &mut Run) -> Result<Fact, String> {
        let world = self.world;
        let (lib, words, upper) = (&world.lib, &world.words, &world.upper);
        let today = self.today;
        let (paper, id) = path.split_once('/').unwrap_or((path, ""));
        let someone = self.traveler.clone();
        let who = || someone.as_ref().ok_or_else(|| format!("{path} needs a traveler"));
        let string = |id: &str| self.gallery.strings.get(id).cloned();
        let rand = &mut self.rand;
        let up_name = |name: &str| upper.upper(lib.shown_name(name));
        let none = Ok(Fact::text(""));
        Ok(match id {
            "Exists" | "Visible" => Fact::text(if right { "YES" } else { "NO" }),
            "NowDate" => self.dated(today),
            "BirthDate" => {
                let mut date = gdate::after_years(today, -who()?.person.meta.age);
                if !right {
                    let shift = rand.next_float() * 1815.0 + 10.0;
                    date += if rand.next_float() < 0.5 { -shift } else { shift };
                }
                self.dated(date)
            }
            "ExpirationDate" => {
                let date = if right {
                    let info = self.papers.iter().find(|p| p.id_with_index() == paper);
                    info.map(|p| p.expiration).ok_or_else(|| format!("{paper} is not on the desk"))?
                } else {
                    today + -(rand.next_float() * 29.0 + 1.0)
                };
                self.dated(date)
            }
            "WorkEndDate" => {
                let (year, month, _) = gdate::split(today);
                let months = parse_float(who()?.var("duration"));
                let month = if right {
                    month + 1 + months.ceil() as i64
                } else {
                    month + months.floor() as i64 - (rand.next_float() * 11.0 + 1.0) as i64
                };
                self.dated(gdate::from_ymd(year + month.div_euclid(12), month.rem_euclid(12), 1))
            }
            "UseDate" => {
                let date = if right { today } else { today + (rand.next_float() * 29.0 + 1.0) };
                self.dated(date)
            }
            "Name" => {
                let real = &who()?.person.name;
                let name = if right {
                    real.clone()
                } else if rand.next_float() >= 0.5 {
                    real.other(&mut run.names, rand)
                } else {
                    real.alias(&mut run.names, words, rand)
                };
                let text = name.formatted(lib.fact(path).and_then(|d| d.format.as_deref()));
                Fact { name: Some(name), ..Fact::text(text) }
            }
            "IssuingCity" => {
                let t = who()?;
                let city = t.var("issuingCity");
                let shown = lib.shown_name(city);
                if right {
                    Fact::shown(city, shown)
                } else if rand.next_float() < 0.25 {
                    let text = words.alias(rand, city);
                    Fact::shown(text, words.alias(rand, shown))
                } else if self.day.harder && rand.next_float() < 0.25 {
                    let text = words.typo(rand, city);
                    Fact::shown(text, words.typo(rand, shown))
                } else {
                    let nation = another(rand, t.var("nation"), |r| lib.random_nation(r, None))?;
                    let city = lib.random_city(rand, &nation).unwrap_or_default();
                    Fact::shown(&city, lib.shown_name(&city))
                }
            }
            "Nation" => {
                let own = who()?.var("nation");
                let nation = if right { own.to_string() } else { another(rand, own, |r| lib.random_nation(r, None))? };
                Fact::shown(nation.to_uppercase(), up_name(&nation))
            }
            "AccessNations" => {
                let count = (rand.next_float() * 3.0 + 2.0) as usize;
                let order = make_shuffled(rand, lib.nations.len());
                // The shuffled order is used twice.
                let mut names: Vec<&str> = order.iter().map(|&i| lib.nations[order[i]].0.as_str()).collect();
                if !right {
                    names.retain(|n| *n != "Arstotzka");
                }
                while names.len() > count {
                    let i = (names.len() as f64 * rand.next_float()) as usize;
                    if names.get(i).is_some_and(|n| !(right && *n == "Arstotzka")) {
                        names.remove(i);
                    }
                }
                let shown = names.iter().map(|n| lib.shown_name(n)).collect::<Vec<_>>().join(", ");
                Fact::shown(names.join(", ").to_uppercase(), upper.upper(&shown))
            }
            "IdNumber" => {
                let number = &who()?.person.id_number;
                Fact::text(if right {
                    number.clone()
                } else if self.day.harder && rand.next_float() < 0.5 {
                    if rand.next_float() < 0.25 { words.typo(rand, number) } else { values::wrong_id_number(rand, number) }
                } else {
                    values::id_number(rand)
                })
            }
            "Gender" => {
                let male = who()?.person.male == (right || confusing);
                let (text, letter) = if male { ("M", "env_lettermale") } else { ("F", "env_letterfemale") };
                Fact { shown: string(letter), ..Fact::text(text) }
            }
            "Face" => Fact::text(if right { "VALID".to_string() } else { who()?.person.face.invalid(rand).to_string() }),
            "Description" => {
                let face = &who()?.person.face;
                let mut table = StringMap::new();
                for (part, piece) in [("shoulders", face.shoulders), ("head", face.head), ("eyes", face.eyes), ("mouth", face.nose_mouth)] {
                    let attr = if right { part.to_string() } else { format!("n{part}") };
                    if let Some(word) = world.faces.attr(face.male, piece, &attr) {
                        table.set(part, word.to_string());
                    }
                }
                let all: Vec<String> = table.into_values().collect();
                Fact::text(pick(rand, &all).map(|w| upper.upper(w)).unwrap_or_default())
            }
            "Fingerprints" | "Thumbprint" => {
                let real = who()?.person.fingerprints;
                let prints = if right { real } else { values::wrong_fingerprints(rand, &real) };
                Fact::text(prints.iter().map(|f| f.to_string()).collect::<String>())
            }
            "Alias" => Fact::text(string("env_noalias").unwrap_or_default()),
            "Height" => {
                let mut cm = who()?.person.height_cm;
                if !right {
                    let change = lerp_scale(rand.next_float(), (0.0, 1.0), (10.0, 20.0)) as i64;
                    cm += if rand.next_float() > 0.5 { change } else { -change };
                }
                Fact::text(format!("{cm}cm"))
            }
            "Weight" => {
                let less = if right { 0 } else { lerp_scale(rand.next_float(), (0.0, 1.0), (3.0, 5.0)) as i64 };
                Fact::text(format!("{}kg", who()?.person.weight - less))
            }
            "Duration" => {
                let own = who()?.var("duration");
                let value = if right { own.to_string() } else { another(rand, own, |r| Ok(lib.random_duration(r, None)))? };
                let shown = lib.durations.iter().find(|d| d.value == value).map_or("UNKNOWN", |d| lib.shown_name(&d.text));
                Fact::shown(&value, shown)
            }
            "Purpose" => {
                let t = who()?;
                let rules = self.day.facts.get("Day/Rules").map_or("", String::as_str);
                let own = t.var("purpose");
                let purpose =
                    if right { own.to_string() } else { another(rand, own, |r| Ok(lib.random_purpose(r, t.var("nation"), rules, true)))? };
                Fact::shown(&purpose, up_name(&purpose))
            }
            "Job" => Fact::shown(who()?.var("job"), lib.shown_name(who()?.var("job"))),
            "District" => {
                let district = who()?.var("district");
                let mut shown = lib.shown_name(district).to_string();
                let mut text = district.to_string();
                if !right {
                    let typo = self.day.harder && rand.next_float() < 0.5;
                    let mut change = |w: &str| if typo { words.typo(rand, w) } else { words.alias(rand, w) };
                    text = change(&text);
                    shown = change(&shown);
                }
                Fact::shown(text, upper.upper(&lib.shown_name("district").replace("$0", &shown)))
            }
            "Nationality" => Fact::shown(who()?.var("nation"), lib.shown_name(who()?.var("nation"))),
            "Contraband" => Fact::text(&who()?.person.contraband),
            "VaccineDates" => {
                let (span, back) = if right { (700.484, 730.484) } else { (2191.452, 3652.42) };
                let mut date = today + (rand.next_float() * span - back);
                let mut dates = Vec::new();
                for _ in 0..who()?.person.num_vaccines {
                    dates.push(gdate::format(date, self.date_format.0));
                    date += rand.next_float() + 1.0;
                }
                Fact::text(dates.join("\n"))
            }
            "VaccineDrugs" => {
                let mut drugs: Vec<&str> = if right { vec!["POLIO"] } else { Vec::new() };
                while drugs.len() < who()?.person.num_vaccines {
                    if let Some(drug) = pick(rand, &lib.vaccines).filter(|d| *d != "POLIO" && !drugs.contains(&d.as_str())) {
                        drugs.push(drug);
                    }
                }
                let order = make_shuffled(rand, drugs.len());
                let drugs: Vec<&str> = order.iter().map(|&i| drugs[i]).collect();
                Fact::shown(drugs.join("\n"), drugs.iter().map(|d| lib.shown_name(d)).collect::<Vec<_>>().join("\n"))
            }
            _ if id.starts_with("Emblem") => {
                Fact::text(if right { "VALID" } else if rand.next_float() < 0.75 { "INVALID" } else { "NONE" })
            }
            _ if id.starts_with("Criminal") => {
                let i = parse_int(&id["Criminal".len()..]);
                let known = (0..self.day.criminals.len() as i64).contains(&i);
                Fact::text(if known { i.to_string() } else { String::new() })
            }
            _ if matches!(paper, "Bulletin" | "Rules") => return self.fact(path).map_or(none, Ok),
            _ => return none,
        })
    }
}

/// Draws until something else than `own` comes.
fn another(rand: &mut Rand, own: &str, mut draw: impl FnMut(&mut Rand) -> Result<Option<String>, String>) -> Result<String, String> {
    loop {
        if let Some(v) = draw(rand)?.filter(|v| v != own) {
            return Ok(v);
        }
    }
}
