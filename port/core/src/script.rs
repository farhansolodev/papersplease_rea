//! Traveler scripts (`Travelers.txt`): an entry turned into the
//! specification of one traveler (`play.day.TravelerContext`,
//! docs/travelers-txt-format.md), and who comes on a day (`play.day.Day`,
//! docs/traveler-creation.md). As scripts/reference/travspec.py. Since
//! milestone 5a1.

use std::collections::HashMap;

use crate::cyclers::{parse_int, FaceCycler, FaceSpec};
use crate::days::DaysTable;
use crate::facts::FactLib;
use crate::rand::{pick, pick_weighted, Rand};
use crate::seeds;
use crate::tabtree::Node;

/// `Std.parseFloat`: the number a text starts with.
pub fn parse_float(text: &str) -> f64 {
    let t = text.trim_start();
    let mut end = 0;
    for (i, _) in t.char_indices().map(|(i, c)| (i + c.len_utf8(), c)) {
        if t[..i].parse::<f64>().is_ok() && t[..i].ends_with(|c: char| c.is_ascii_digit() || c == '.') {
            end = i;
        }
    }
    t[..end].parse().unwrap_or(f64::NAN)
}

/// `StringUtil.splitAndTrim`: the pieces, trimmed, without the empty ones.
pub fn split_and_trim(text: &str, separator: char) -> Vec<String> {
    text.split(separator).map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect()
}

/// `app.ExpressionTester.test`. `lookup` gives what the left side stands for
/// (none: nothing).
fn holds(left: &str, op: &str, right: &str, lookup: &mut dyn FnMut(&str) -> Option<String>) -> bool {
    let left = if left == "PASSTHROUGH" { left.to_string() } else { lookup(left).unwrap_or_default() };
    let (left, right) = (left.to_lowercase(), right.to_lowercase());
    let (a, b) = (parse_int(&left), parse_int(&right));
    match op {
        "==" => left == right,
        "!=" => left != right,
        "has" => left.contains(&right),
        "!has" => !left.contains(&right),
        "<" => a < b,
        "<=" => a <= b,
        ">" => a > b,
        ">=" => a >= b,
        _ => false,
    }
}

/// A condition: comparisons joined by `&&` and `||`, read from left to right
/// and stopped as soon as one decides.
pub fn condition(words: &[String], lookup: &mut dyn FnMut(&str) -> Option<String>) -> Result<bool, String> {
    let [left, op, right, rest @ ..] = words else { return Err(format!("invalid conditional: {}", words.join(" "))) };
    let result = holds(left, op, right, lookup);
    match (rest.first().map(String::as_str), result) {
        (Some("||"), false) | (Some("&&"), true) => condition(&rest[1..], lookup),
        _ => Ok(result),
    }
}

/// Set when the script chose the error at random.
pub const ERROR_AT_RANDOM: &str = "error_setRandomly";

/// `TravelerSpec`: what a script asks for.
#[derive(Debug, Clone, Default)]
pub struct Spec {
    pub entry: String,
    pub vars: HashMap<String, String>,
    /// The last one added comes first.
    pub papers: Vec<String>,
    /// Named groups of fact paths.
    pub fact_groups: Vec<(String, Vec<String>)>,
    /// An error written in the entry itself: its first word and its lines.
    pub own_error: Option<Node>,
    /// The entry's answer lines, for the booth's rules.
    pub responses: Vec<Node>,
}

impl Spec {
    pub fn var(&self, name: &str) -> Option<&str> {
        self.vars.get(name).map(String::as_str)
    }
}

/// What scripts are read with.
pub struct ScriptContext<'a> {
    pub travelers: &'a Node,
    pub lib: &'a FactLib,
    /// `Day/...`.
    pub day_facts: &'a HashMap<String, String>,
    /// `Game/...` and `Night/...`.
    pub story_facts: &'a HashMap<String, String>,
}

impl ScriptContext<'_> {
    /// An `=` line: a variable set to one of its choices by weight (one draw
    /// even for a single one), or taken away.
    fn assign(&self, rand: &mut Rand, node: &Node, vars: &mut HashMap<String, String>) -> Result<(), String> {
        let mut choices: Vec<(String, f64)> = Vec::new();
        if node.nodes.is_empty() {
            for word in node.params.iter().skip(2) {
                choices.push(match word.rsplit_once(':') {
                    Some((value, weight)) => (value.to_string(), parse_float(weight)),
                    None => (word.clone(), 1.0),
                });
            }
        }
        for child in &node.nodes {
            let weight = child.params.get(1).map_or(0.0, |w| parse_float(w));
            if child.params[0] != "x" || weight == 0.0 {
                return Err(format!("invalid choice: {}", child.params.join(" ")));
            }
            choices.push((child.params[2..].join(" "), weight));
        }
        let Some(name) = node.params.get(1) else { return Ok(()) };
        let value = if choices.is_empty() { None } else { pick_weighted(rand, &choices) };
        match value {
            Some(v) => drop(vars.insert(name.clone(), v)),
            None => drop(vars.remove(name)),
        }
        if name == "error" {
            match choices.len() {
                0 => drop(vars.remove(ERROR_AT_RANDOM)),
                1 => {}
                _ => drop(vars.insert(ERROR_AT_RANDOM.into(), "YES".into())),
            }
        }
        Ok(())
    }

    /// `applyToSpec`. False: a `BREAK` was reached, which ends everything.
    fn apply(&self, rand: &mut Rand, spec: &mut Spec, node: &Node) -> Result<bool, String> {
        for child in &node.nodes {
            let p = &child.params;
            let word = |i: usize| p.get(i).cloned().ok_or_else(|| format!("a word is missing: {}", p.join(" ")));
            match p[0].as_str() {
                "=" => self.assign(rand, child, &mut spec.vars)?,
                "?" => {
                    let yes = condition(&p[1..], &mut |left| {
                        if left == "RANDOM100" {
                            Some(((rand.next_float() * 100.0) as i64).to_string())
                        } else if left.starts_with("Day/") {
                            self.day_facts.get(left).cloned()
                        } else if left.contains('/') {
                            self.story_facts.get(left).cloned()
                        } else {
                            spec.vars.get(left).cloned()
                        }
                    })?;
                    if yes && !self.apply(rand, spec, child)? {
                        return Ok(false);
                    }
                }
                "INCLUDE" => {
                    let id = word(1)?;
                    let entry = self.travelers.find(&id).ok_or_else(|| format!("included traveler not found: {id}"))?;
                    if !self.apply(rand, spec, entry)? {
                        return Ok(false);
                    }
                }
                "BREAK" => return Ok(false),
                "+" => spec.papers.insert(0, word(1)?),
                "-" => {
                    if let Some(at) = spec.papers.iter().position(|x| Some(x) == p.get(1)) {
                        spec.papers.remove(at);
                    }
                }
                "MANUALPAPERS" => drop(spec.vars.insert("MANUALPAPERS".into(), "true".into())),
                ">" => spec.responses.push(child.clone()),
                "(" => spec.fact_groups.push((word(1)?, child.nodes.iter().map(|c| c.params[0].clone()).collect())),
                "*" => spec.own_error = Some(Node { params: p[1..].to_vec(), nodes: child.nodes.clone() }),
                _ => return Err(format!("unknown line in a traveler: {}", p.join(" "))),
            }
        }
        Ok(true)
    }

    /// `makeTravelerSpec`: the entry read through, then what it left open
    /// filled in at random.
    pub fn spec(&self, entry: &str, rand: &mut Rand) -> Result<Spec, String> {
        let node = self.travelers.find(entry).ok_or_else(|| format!("traveler not found: {entry}"))?;
        let mut spec = Spec { entry: entry.to_string(), ..Spec::default() };
        self.apply(rand, &mut spec, node)?;
        if let Some(other) = spec.var("fallback") {
            return self.spec(other, rand); // the first attempt is thrown away
        }
        let rules = self.day_facts.get("Day/Rules").map_or("", String::as_str);
        let lib = self.lib;
        let v = &mut spec.vars;
        let has = |v: &HashMap<String, String>, k: &str| v.contains_key(k);
        fn put(v: &mut HashMap<String, String>, key: &str, value: Option<String>) {
            if let Some(value) = value {
                v.insert(key.into(), value);
            }
        }
        if !has(v, "nation") {
            let nation = lib.random_nation(rand, v.get("purpose").map(String::as_str))?;
            put(v, "nation", nation);
        }
        let nation = v.get("nation").cloned().unwrap_or_default();
        if v.get("purpose").is_none_or(|p| p == "random") {
            v.remove("purpose");
            put(v, "purpose", lib.random_purpose(rand, &nation, rules, false));
        }
        let purpose = v.get("purpose").cloned().unwrap_or_default();
        if !has(v, "job") {
            put(v, "job", pick(rand, &lib.jobs).cloned());
        }
        if !has(v, "district") {
            put(v, "district", pick(rand, &lib.districts).cloned());
        }
        if !has(v, "duration") {
            put(v, "duration", lib.random_duration(rand, Some(&purpose)));
        }
        match v.get("issuingCity").map(|c| c.replace('-', " ")) {
            Some(city) => put(v, "issuingCity", Some(city)),
            None => put(v, "issuingCity", lib.random_city(rand, &nation)),
        }
        if has(v, "gender") {
            put(v, "genderForced", Some("YES".into()));
        } else {
            put(v, "gender", Some(if rand.next_float() > 0.5 { "M" } else { "F" }.into()));
        }
        if spec.var("MANUALPAPERS") != Some("true") {
            for paper in lib.papers_for(&purpose, rules) {
                if !spec.papers.iter().any(|p| p == paper) {
                    spec.papers.insert(0, paper.to_string());
                }
            }
        }
        Ok(spec)
    }
}

/// A wanted criminal of the day: the entry the face is kept for, if any.
#[derive(Debug, Clone)]
pub struct Criminal {
    pub entry: Option<String>,
    pub face: FaceSpec,
    pub used: bool,
}

/// The parts of `play.day.Day` that decide who comes.
#[derive(Debug, Clone)]
pub struct StoryDay {
    pub number: u32,
    pub facts: HashMap<String, String>,
    pub criminals: Vec<Criminal>,
    pub confiscation: Option<String>,
    pub harder: bool,
    /// The papers the day itself lays on the desk.
    pub papers: Vec<String>,
    pub rand: Rand,
    ids: Vec<String>,
    made: usize,
}

impl StoryDay {
    pub fn new(table: &DaysTable, number: u32, story_seed: i32, faces: &mut FaceCycler, story: &HashMap<String, String>) -> StoryDay {
        let day = number.to_string();
        let cell = |row: &str| table.cell(&day, row);
        let mut rand = seeds::travelers(number as i32, story_seed);
        let mut ids = split_and_trim(cell("TRAVELERS"), '\n');
        ids.extend(Some(cell("FILL")).filter(|f| !f.is_empty()).map(str::to_string));
        if let Some(visitor) = story.get(&format!("Game/Visitor{number}")).filter(|v| !v.is_empty()) {
            ids.insert(0, visitor.clone());
        }
        let rules = table.accumulated(&day, "RULES");
        let features = table.accumulated(&day, "FEATURES");
        let harder = features.iter().any(|f| f == "HARDER");
        let facts = HashMap::from([
            ("Day/Rules".to_string(), rules.iter().map(|r| format!("{r};")).collect::<String>()),
            ("Day/Id".to_string(), day.clone()),
            ("Day/Features".to_string(), features.join(";") + ";"),
        ]);
        // Three criminals every day, shown or not: a face written in the
        // table, then faces from the cycler, a draw each for the gender.
        let mut criminals = Vec::new();
        if let Some((entry, face)) = cell("CRIMFACE").rsplit_once(':') {
            let face = FaceSpec::from_text(&mut rand, face.trim());
            criminals.push(Criminal { entry: Some(entry.trim().to_string()), face, used: false });
        }
        while criminals.len() < 3 {
            let male = rand.next_float() > 0.5;
            criminals.push(Criminal { entry: None, face: faces.next(male), used: false });
        }
        let confiscation = Some(cell("CONFISCATE").replace("&amp;", "&")).filter(|c| !c.is_empty());
        let papers = split_and_trim(cell("PAPERS"), '\n');
        StoryDay { number, facts, criminals, confiscation, harder, papers, rand, ids, made: 0 }
    }

    /// The next entry: the list in order, then its last one again and again.
    pub fn next_entry(&mut self) -> Result<String, String> {
        let at = self.made.min(self.ids.len().saturating_sub(1));
        self.made += 1;
        self.ids.get(at).cloned().ok_or_else(|| format!("day {} has no travelers", self.number))
    }

    /// The face a traveler of `entry` shares with a wanted criminal: the one
    /// kept for the entry, else one not used yet (one draw).
    pub fn pick_criminal(&self, rand: &mut Rand, entry: &str, male: bool, gender_forced: bool) -> Option<usize> {
        if let Some(i) = self.criminals.iter().position(|c| c.entry.as_deref() == Some(entry)) {
            return Some(i);
        }
        let fits = |c: &Criminal| !c.used && c.entry.is_none() && (!gender_forced || c.face.male == male);
        let free: Vec<usize> = (0..self.criminals.len()).filter(|&i| fits(&self.criminals[i])).collect();
        if free.is_empty() { None } else { pick(rand, &free).copied() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tabtree;

    fn words(text: &str) -> Vec<String> {
        text.split(' ').map(str::to_string).collect()
    }

    #[test]
    fn numbers_are_read_from_the_start_of_a_text() {
        assert_eq!((parse_float("0.07"), parse_float("12 days"), parse_float("2.5x")), (0.07, 12.0, 2.5));
        assert!(parse_float("FOREVER").is_nan());
        assert_eq!((parse_int(" -12a"), parse_int("x")), (-12, 0));
    }

    #[test]
    fn conditions_stop_as_soon_as_one_decides() {
        let mut asked = Vec::new();
        let mut look = |l: &str| {
            asked.push(l.to_string());
            Some(if l == "a" { "Yes" } else { "7" }.to_string())
        };
        assert!(condition(&words("a == yes || b > 9"), &mut look).unwrap());
        assert!(!condition(&words("a != yes && b > 9"), &mut look).unwrap());
        assert!(condition(&words("a has es && n >= 7"), &mut look).unwrap());
        assert!(condition(&words("a =="), &mut look).is_err());
        assert_eq!(asked, ["a", "a", "a", "n"]);
    }

    #[test]
    fn a_script_sets_includes_and_breaks() {
        let tree = tabtree::parse(
            "T\n\t= nation Aa\n\t= gender F\n\tMANUALPAPERS\n\t+ One\n\t+ Two\n\t? nation == Aa\n\t\tINCLUDE U\n\t+ Never\nU\n\t- One\n\t= error A:1 B:0\n\tBREAK\n",
        )
        .unwrap();
        let lib = FactLib::parse(
            r#"<f><nation name="Aa" cities="X"/><purpose val="p" nations="Aa"/><district val="D"/><job val="J"/><duration val="1" purposes="p"/></f>"#,
        );
        let none = HashMap::new();
        let ctx = ScriptContext { travelers: &tree, lib: &lib, day_facts: &none, story_facts: &none };
        let s = ctx.spec("T", &mut Rand::new(4)).unwrap();
        assert_eq!(s.papers, ["Two"]);
        assert_eq!((s.var("error"), s.var(ERROR_AT_RANDOM)), (Some("A"), Some("YES")));
        assert_eq!((s.var("purpose"), s.var("issuingCity"), s.var("genderForced")), (Some("p"), Some("X"), Some("YES")));
    }
}
