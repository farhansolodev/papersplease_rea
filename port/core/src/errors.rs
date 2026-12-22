//! Which error a traveler comes with (`Errors.txt`; `data.ErrorLib`,
//! `data.ErrorMaker`; docs/errors-txt-format.md, docs/traveler-creation.md),
//! as scripts/reference/errormaker.py. Since milestone 5a1. What an error
//! then does to the papers is in `booth_env.rs`.

use std::collections::HashMap;

use crate::rand::Rand;
use crate::script::{condition, Spec, ERROR_AT_RANDOM};
use crate::tabtree::{self, Node};

/// The groups an error is not taken from again soon.
const RECENT_GROUPS: usize = 5;

#[derive(Debug, Clone, PartialEq)]
pub struct ErrorDef {
    pub id: String,
    group: String,
    /// What it does, and what it needs (`\` lines).
    pub node: Node,
}

/// A search pattern of a script's `error`: the parts of regular expressions
/// the game's files use (letters as they are in any case, `.*`, `^` and
/// `(?!word)`).
#[derive(Debug, PartialEq)]
enum Part {
    Text(String),
    Any,
    Start,
    NotHere(String),
}

fn parts(pattern: &str) -> Vec<Part> {
    let mut out = Vec::new();
    let mut rest = pattern;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix(".*") {
            out.push(Part::Any);
            rest = r;
        } else if let Some(r) = rest.strip_prefix('^') {
            out.push(Part::Start);
            rest = r;
        } else if let Some((word, r)) = rest.strip_prefix("(?!").and_then(|r| r.split_once(')')) {
            out.push(Part::NotHere(word.to_string()));
            rest = r;
        } else {
            let end = [rest.find(".*"), rest.find('^'), rest.find("(?!")].into_iter().flatten().filter(|&i| i > 0).min();
            let (text, r) = rest.split_at(end.unwrap_or(rest.len()));
            out.push(Part::Text(text.to_string()));
            rest = r;
        }
    }
    out
}

fn matches_at(parts: &[Part], text: &str, at: usize) -> bool {
    let Some(part) = parts.first() else { return true };
    let rest = &parts[1..];
    match part {
        Part::Text(t) => text[at..].starts_with(t.as_str()) && matches_at(rest, text, at + t.len()),
        Part::Any => (at..=text.len()).any(|i| text.is_char_boundary(i) && matches_at(rest, text, i)),
        Part::Start => at == 0 && matches_at(rest, text, at),
        Part::NotHere(t) => !text[at..].starts_with(t.as_str()) && matches_at(rest, text, at),
    }
}

/// Whether a pattern is found anywhere in a text, in any case.
fn found(pattern: &str, text: &str) -> bool {
    let (parts, text) = (parts(&pattern.to_lowercase()), text.to_lowercase());
    (0..=text.len()).any(|at| text.is_char_boundary(at) && matches_at(&parts, &text, at))
}

/// `data.ErrorContext`: what an error's needs are held against.
#[derive(Debug, Clone)]
pub struct ErrorContext {
    papers: Vec<String>,
    data: HashMap<&'static str, String>,
    ignored_groups: Vec<String>,
}

impl ErrorContext {
    pub fn new(day_facts: &HashMap<String, String>, spec: &Spec, confiscation: Option<&str>) -> ErrorContext {
        let day = |k: &str| day_facts.get(k).cloned().unwrap_or_default();
        let var = |k: &str| spec.var(k).unwrap_or("").to_string();
        let data = HashMap::from([
            ("FEATURES", day("Day/Features")),
            ("RULES", day("Day/Rules")),
            ("NATION", var("nation")),
            ("PURPOSE", var("purpose")),
            ("DISTRICT", var("district")),
            ("CONFISCATION", confiscation.unwrap_or("").to_string()),
            ("FILTER", String::new()),
        ]);
        ErrorContext { papers: spec.papers.clone(), data, ignored_groups: Vec::new() }
    }
}

impl ErrorDef {
    pub fn new(node: Node) -> ErrorDef {
        let id = node.params.first().cloned().unwrap_or_default();
        ErrorDef { group: node.params.get(1).unwrap_or(&id).clone(), id, node }
    }

    /// Whether everything it needs is there: a paper by its name, or a
    /// condition.
    fn possible(&self, context: &ErrorContext) -> Result<bool, String> {
        for need in self.node.nodes.iter().filter(|n| n.params[0] == "\\") {
            let words = &need.params[1..];
            let met = match words.len() {
                1 => context.papers.contains(&words[0]),
                0 | 2 => true,
                _ => condition(words, &mut |left| Some(context.data.get(left).map_or(left, String::as_str).to_string()))?,
            };
            if !met {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The paper an error keeps back (`<paper>-...-Hidden...`).
    fn hidden_paper(&self) -> Option<&str> {
        self.id.contains("-Hidden").then(|| self.id.split('-').next().unwrap_or(""))
    }
}

#[derive(Debug, Clone, Default)]
pub struct ErrorLib {
    random: Vec<ErrorDef>,
    always: Vec<ErrorDef>,
}

impl ErrorLib {
    pub fn parse(text: &str) -> Result<ErrorLib, String> {
        let mut root = tabtree::parse(text)?;
        tabtree::expand_templates(&mut root)?;
        let mut lib = ErrorLib::default();
        for node in root.nodes.into_iter().filter(|n| n.params.first().is_some_and(|p| !p.starts_with('*'))) {
            let error = ErrorDef::new(node);
            if error.id.starts_with("ALWAYS") { &mut lib.always } else { &mut lib.random }.push(error);
        }
        Ok(lib)
    }

    pub fn find(&self, id: &str) -> Option<&ErrorDef> {
        self.random.iter().find(|e| e.id == id)
    }

    /// The errors every traveler they fit gets.
    pub fn always(&self, context: &ErrorContext) -> Result<Vec<ErrorDef>, String> {
        let mut out = Vec::new();
        for e in &self.always {
            if e.possible(context)? {
                out.push(e.clone());
            }
        }
        Ok(out)
    }
}

/// `data.ErrorMaker`: one for the day, so that errors of the same kind do
/// not come soon after each other.
#[derive(Debug, Clone, Default)]
pub struct ErrorMaker {
    /// Newest first.
    recent: Vec<String>,
}

impl ErrorMaker {
    /// `makeError`: one of the errors any of the patterns finds: first a
    /// group, then one of it (a draw each); a rare one is given back every
    /// other time and drawn again.
    pub fn make(&mut self, lib: &ErrorLib, patterns: &str, context: &ErrorContext, rand: &mut Rand) -> Result<Option<ErrorDef>, String> {
        let mut groups: Vec<(&str, Vec<&ErrorDef>)> = Vec::new();
        for e in &lib.random {
            if context.ignored_groups.contains(&e.group) || !patterns.split(' ').any(|p| found(p, &e.id)) || !e.possible(context)? {
                continue;
            }
            match groups.iter_mut().find(|(g, _)| *g == e.group) {
                Some((_, list)) => list.push(e),
                None => groups.push((&e.group, vec![e])),
            }
        }
        if groups.is_empty() {
            return Ok(None);
        }
        for recent in &self.recent {
            if groups.len() < 2 {
                break;
            }
            groups.retain(|(g, _)| g != recent);
        }
        let draw = |rand: &mut Rand| {
            let group = &groups[((groups.len() as f64 * rand.next_float()) as usize).min(groups.len() - 1)].1;
            group[((group.len() as f64 * rand.next_float()) as usize).min(group.len() - 1)]
        };
        let mut error = draw(rand);
        if error.id.contains("<rare>") && rand.next_float() < 0.5 {
            error = draw(rand);
        }
        self.recent.insert(0, error.group.clone());
        if self.recent.len() >= RECENT_GROUPS {
            // The first one equal to the oldest goes.
            let oldest = self.recent.last().cloned();
            let at = self.recent.iter().position(|g| Some(g) == oldest.as_ref()).unwrap();
            self.recent.remove(at);
        }
        Ok(Some(error.clone()))
    }

    /// The roll for a second error: only after one the script drew at
    /// random, and only when that one can stay unnoticed (something said, or
    /// a paper kept back).
    #[allow(clippy::too_many_arguments)]
    pub fn additional(
        &mut self,
        lib: &ErrorLib,
        chances: (f64, f64),
        spec: &Spec,
        error: Option<&ErrorDef>,
        context: &mut ErrorContext,
        rand: &mut Rand,
    ) -> Result<Option<ErrorDef>, String> {
        let Some(error) = error else { return Ok(None) };
        if spec.own_error.is_some() || spec.var(ERROR_AT_RANDOM) != Some("YES") || spec.var("preventAdditionalError").is_some() {
            return Ok(None);
        }
        context.data.entry("FILTER").or_default().push_str(";ADDITIONAL");
        context.ignored_groups.push(error.group.clone());
        let (speech, hidden) = chances;
        match error.hidden_paper() {
            None if error.id.contains("<speech>") && rand.next_float() < speech => self.make(lib, "<generic>", context, rand),
            None => Ok(None),
            Some(paper) if rand.next_float() < hidden => {
                let alone = ErrorContext { papers: vec![paper.to_string()], data: context.data.clone(), ignored_groups: Vec::new() };
                self.make(lib, "<generic>", &alone, rand)
            }
            Some(_) => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_find_what_the_game_files_ask_for() {
        assert!(found("<generic>", "Passport-Expired<GENERIC>"));
        assert!(found("<.*>", "A<b>c") && !found("<.*>", "A<b"));
        assert!(found("diplomat.*<deny>", "X-Diplomat-Y<deny>"));
        assert!(found("^(?!Passport).*<missing>", "Permit<missing>"));
        assert!(!found("^(?!Passport).*<missing>", "Passport<missing>"));
    }

    #[test]
    fn errors_need_their_papers_and_do_not_repeat_soon() {
        let lib = ErrorLib::parse("A-1 A\n\t\\ P\n\t! P/X\nA-2 A\nB-1\n\t\\ RULES has RuleX\nALWAYS-1\n").unwrap();
        let day = HashMap::from([("Day/Rules".to_string(), "RuleX;".to_string())]);
        let context = ErrorContext::new(&day, &Spec::default(), None);
        assert_eq!(lib.always(&context).unwrap().len(), 1);
        let (mut maker, mut rand) = (ErrorMaker::default(), Rand::new(3));
        let ids: Vec<String> = (0..6).map(|_| maker.make(&lib, "-", &context, &mut rand).unwrap().unwrap().id).collect();
        assert!(!ids.contains(&"A-1".to_string()), "its paper is not there");
        assert!(ids.contains(&"A-2".to_string()) && ids.contains(&"B-1".to_string()));
        assert_eq!(maker.make(&lib, "none", &context, &mut rand).unwrap(), None);
    }
}
