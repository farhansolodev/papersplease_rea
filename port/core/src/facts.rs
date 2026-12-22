//! `Facts.xml` as the game holds it (`data.FactLib` and `data.WorldDef`;
//! docs/facts-xml-format.md): every document with its facts, the links by
//! which one fact's value makes another wrong, and the world a traveler is
//! made from (nations, purposes, papers they need). As
//! scripts/reference/factlib.py and travspec.py. Written for milestone 4d
//! (the rulebook's facts), the whole file since 5a1.
//!
//! Not here yet: the citations' texts, the confiscation rules, the token
//! order.

use std::collections::HashMap;

use crate::cyclers::parse_int;
use crate::haxemap::StringMap;
use crate::rand::{pick, pick_weighted, Rand};
use crate::script::{parse_float, split_and_trim};
use crate::xmlscan::tags;

/// One fact's value: `text` names a picture or is compared with other
/// facts, `shown` is what a page prints (they differ only when the file
/// gives a `loc`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FactValue {
    pub text: String,
    pub shown: String,
}

/// What an `<invalidate>` says: this fact makes the one at `path` wrong.
#[derive(Debug, Clone, Default)]
struct Link {
    path: String,
    when: Option<String>,
    when_not: Option<String>,
    nation: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct FactDef {
    pub id: String,
    /// `<paper>/<id>` (`<paper>` for an empty id).
    pub path: String,
    pub value: FactValue,
    /// Made again when the fact is put right.
    pub editable: bool,
    /// How a name is laid out.
    pub format: Option<String>,
    pub prefix: String,
    /// The days an expiry date lies ahead, from and to.
    range: (f64, f64),
    links: Vec<Link>,
}

#[derive(Debug, Clone, Default)]
pub struct Document {
    pub id: String,
    pub facts: Vec<FactDef>,
    /// Several may lie on the desk.
    pub multi: bool,
    pub money: i64,
    /// `day` or `game`; none goes with its traveler.
    pub stay: Option<String>,
    /// The confusing facts it settles.
    pub clears: Vec<String>,
}

#[derive(Debug, Clone)]
struct Purpose {
    id: String,
    chance: f64,
    rule: Option<String>,
    nations: Vec<String>,
    for_invalid: bool,
}

#[derive(Debug, Clone)]
struct AutoPaper {
    id: String,
    rule: Option<String>,
    purposes: Option<Vec<String>>,
}

#[derive(Debug, Clone)]
pub struct Duration {
    /// In months, as text.
    pub value: String,
    pub text: String,
    purposes: String,
}

#[derive(Debug, Clone, Default)]
pub struct FactLib {
    pub documents: Vec<Document>,
    /// Name and issuing cities.
    pub nations: Vec<(String, Vec<String>)>,
    pub districts: Vec<String>,
    pub jobs: Vec<String>,
    pub vaccines: Vec<String>,
    pub durations: Vec<Duration>,
    pub speech_additional: f64,
    pub hidden_additional: f64,
    purposes: Vec<Purpose>,
    auto_papers: Vec<AutoPaper>,
    names: HashMap<String, String>,
}

impl FactLib {
    pub fn parse(xml: &str) -> FactLib {
        let mut lib = FactLib::default();
        for tag in tags(xml) {
            let get = |k: &str| tag.attr(k).unwrap_or("").to_string();
            let some = |k: &str| tag.attr(k).map(str::to_string);
            match tag.name.as_str() {
                "nation" => lib.nations.push((get("name"), get("cities").split(';').map(str::to_string).collect())),
                "purpose" => lib.purposes.push(Purpose {
                    id: get("val"),
                    chance: tag.attr("chance").map_or(1.0, parse_float),
                    rule: some("rule"),
                    nations: split_and_trim(&get("nations"), ' '),
                    for_invalid: tag.attr("chooseforinvalid").is_none_or(|v| v == "true"),
                }),
                "autopaper" => lib.auto_papers.push(AutoPaper {
                    id: get("id"),
                    rule: some("rule"),
                    purposes: tag.attr("purposes").map(|p| split_and_trim(p, ' ')),
                }),
                "duration" => lib.durations.push(Duration { value: get("val"), text: get("text"), purposes: get("purposes") }),
                "district" => lib.districts.push(get("val")),
                "job" => lib.jobs.push(get("val")),
                "vaccine" => lib.vaccines.push(get("val")),
                "loc" => {
                    lib.names.insert(get("id"), get("val"));
                }
                "misc" => {
                    lib.speech_additional = parse_float(&get("speechAdditionalErrorPerc"));
                    lib.hidden_additional = parse_float(&get("hiddenAdditionalErrorPerc"));
                }
                "paper" => lib.documents.push(Document {
                    id: get("id"),
                    multi: tag.attr("multi") == Some("true"),
                    money: parse_int(&get("money")),
                    stay: some("stay"),
                    ..Document::default()
                }),
                "fact" => {
                    let Some(doc) = lib.documents.last_mut() else { continue };
                    let id = get("id");
                    let mut range = (10.0, 30.0);
                    if let Some((low, high)) = tag.attr("range").and_then(|r| r.split_once(' ')) {
                        range = (parse_float(low), parse_float(high));
                    }
                    let text = get("val");
                    let shown = some("loc").unwrap_or_else(|| text.clone());
                    doc.facts.push(FactDef {
                        path: String::new(),
                        id,
                        value: FactValue { text, shown },
                        editable: tag.attr("editable") == Some("true"),
                        format: some("format"),
                        prefix: get("prefix"),
                        range,
                        links: Vec::new(),
                    });
                }
                // Attribute names are read as they are written: the file's
                // `whennot` is not one the game knows.
                "invalidate" => {
                    let link = Link { path: get("path"), when: some("when"), when_not: some("whenNot"), nation: some("nation") };
                    if let Some(fact) = lib.documents.last_mut().and_then(|d| d.facts.last_mut()) {
                        fact.links.push(link);
                    }
                }
                "clearconfusion" => {
                    if let Some(doc) = lib.documents.last_mut() {
                        doc.clears.push(get("path"));
                    }
                }
                _ => {}
            }
        }
        lib.expand();
        lib
    }

    /// The facts that stand for one per nation, and the lists named in
    /// values; then every fact's path.
    fn expand(&mut self) {
        let lines = |list: &[String]| list.iter().map(|n| self.shown_name(n)).collect::<Vec<_>>().join("\n");
        let cities: Vec<(String, String)> = self.nations.iter().map(|(n, c)| (n.clone(), lines(c))).collect();
        let districts = lines(&self.districts);
        for doc in &mut self.documents {
            let mut out = Vec::with_capacity(doc.facts.len());
            for fact in doc.facts.drain(..) {
                // Without a `loc` of its own the shown text follows the value.
                let own = fact.value.shown != fact.value.text;
                let mut add = |id: String, text: String| {
                    let shown = if own { fact.value.shown.clone() } else { text.clone() };
                    let path = if id.is_empty() { doc.id.clone() } else { format!("{}/{id}", doc.id) };
                    out.push(FactDef { id, path, value: FactValue { text, shown }, ..fact.clone() });
                };
                let text = &fact.value.text;
                if fact.id.contains("[NATIONS]") {
                    for (nation, cities) in &cities {
                        let text = text.replace("[ISSUINGCITIES]", cities).replace("[NATIONS]", nation);
                        add(fact.id.replace("[NATIONS]", nation), text);
                    }
                } else {
                    add(fact.id.clone(), text.replace("[DISTRICTS]", &districts));
                }
            }
            doc.facts = out;
        }
    }

    /// `getLocalized`: a name through the language table.
    pub fn shown_name<'a>(&'a self, name: &'a str) -> &'a str {
        self.names.get(name).map_or(name, String::as_str)
    }

    pub fn document(&self, id: &str) -> Option<&Document> {
        self.documents.iter().find(|d| d.id == id)
    }

    /// A fact's definition by its path.
    pub fn fact(&self, path: &str) -> Option<&FactDef> {
        let id = path.split('/').next().unwrap_or("");
        self.document(id)?.facts.iter().find(|f| f.path == path)
    }

    /// `getFacts`: a document's facts in the order the game walks them (a
    /// hash table's, not the file's).
    pub fn facts_in_walking_order(&self, id: &str) -> Vec<&FactDef> {
        let mut table = StringMap::new();
        for fact in self.document(id).map_or(&[][..], |d| &d.facts) {
            table.set(&fact.path, fact);
        }
        table.into_values().collect()
    }

    /// Whether the fact at `path`, with this value, makes the one at `other`
    /// wrong for somebody of `nation`.
    pub fn invalidates(&self, path: &str, value: &str, nation: &str, other: &str) -> bool {
        self.fact(path).is_some_and(|f| {
            f.links.iter().any(|l| {
                l.path == other
                    && l.nation.as_ref().is_none_or(|n| n == nation)
                    && l.when.as_ref().is_none_or(|w| w == value)
                    && l.when_not.as_ref().is_none_or(|w| w != value)
            })
        })
    }

    /// `generateExpirationDate`: one draw for a document that expires, none
    /// otherwise.
    pub fn expiration(&self, id: &str, rand: &mut Rand, now: f64, months: f64) -> f64 {
        let fact = self.document(id).and_then(|d| d.facts.iter().find(|f| f.id == "ExpirationDate"));
        let Some((mut low, mut high)) = fact.map(|f| f.range) else { return now };
        if months != 0.0 && high > 700.0 {
            low = low.max(months * 31.0 + 5.0);
            high = high.max(low + 60.0);
        }
        now + (rand.next_float() * (high - low) + low)
    }

    pub fn random_nation(&self, rand: &mut Rand, purpose: Option<&str>) -> Result<Option<String>, String> {
        let Some(purpose) = purpose else { return Ok(pick(rand, &self.nations).map(|(n, _)| n.clone())) };
        let p = self.purposes.iter().find(|p| p.id == purpose).ok_or_else(|| format!("unknown purpose: {purpose}"))?;
        Ok(pick(rand, &p.nations).cloned())
    }

    /// A purpose somebody of `nation` can have under the day's rules
    /// (`wrong`: only those a wrong answer may name).
    pub fn random_purpose(&self, rand: &mut Rand, nation: &str, rules: &str, wrong: bool) -> Option<String> {
        let choices: Vec<(String, f64)> = self
            .purposes
            .iter()
            .filter(|p| !wrong || p.for_invalid)
            .filter(|p| p.nations.iter().any(|n| n == nation) && p.rule.as_ref().is_none_or(|r| rules.contains(r.as_str())))
            .map(|p| (p.id.clone(), p.chance))
            .collect();
        pick_weighted(rand, &choices)
    }

    pub fn random_duration(&self, rand: &mut Rand, purpose: Option<&str>) -> Option<String> {
        let fitting: Vec<&Duration> = self.durations.iter().filter(|d| purpose.is_none_or(|p| d.purposes.contains(p))).collect();
        pick(rand, &fitting).map(|d| d.value.clone())
    }

    pub fn random_city(&self, rand: &mut Rand, nation: &str) -> Option<String> {
        match self.nations.iter().find(|(n, _)| n == nation) {
            Some((_, cities)) => pick(rand, cities).cloned(),
            None => Some("UNKNOWN".into()), // no draw
        }
    }

    /// The papers somebody with this purpose needs under the day's rules.
    pub fn papers_for(&self, purpose: &str, rules: &str) -> Vec<&str> {
        self.auto_papers
            .iter()
            .filter(|a| a.purposes.as_ref().is_none_or(|p| p.iter().any(|x| x == purpose)))
            .filter(|a| a.rule.as_ref().is_none_or(|r| rules.contains(r.as_str())))
            .map(|a| a.id.as_str())
            .collect()
    }
}

/// The facts of the paper `paper_id`, by fact id.
pub fn paper_facts(facts_xml: &str, paper_id: &str) -> HashMap<String, FactValue> {
    let lib = FactLib::parse(facts_xml);
    lib.document(paper_id).map(|d| d.facts.iter().map(|f| (f.id.clone(), f.value.clone())).collect()).unwrap_or_default()
}

/// The day's rule table (`Day` constructor): `Rule0`, `Rule1`, ... stand
/// for the day's rules in the order of its list (`Day/Rules`, each name
/// followed by `;`).
pub fn rule_table(rules: &str) -> HashMap<String, String> {
    rules
        .split(';')
        .filter(|r| !r.is_empty())
        .enumerate()
        .map(|(i, r)| (format!("Rule{i}"), r.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FACTS: &str = r#"<facts>
        <nations><nation name="Aa" cities="One;Two"/><nation name="Bb" cities="Three"/></nations>
        <districts><district val="North"/><district val="South"/></districts>
        <locs><loc id="Two" val="Deux"/><loc id="South" val="Sud"/></locs>
        <paper id="Other"><fact id="X" val="not this one"/></paper>
        <paper id="Rules">
          <fact id="RuleA" val="Text a"/>
          <!-- <fact id="Old" val="commented out"/> -->
          <fact id="[NATIONS]-Cover" val="Cover[NATIONS].png"/>
          <fact id="[NATIONS]-Cities" val="[ISSUINGCITIES]"/>
          <fact id="Home-Districts" val="[DISTRICTS]"/>
          <fact id="Shown" val="k" loc="Key"/>
          <fact id="Empty"/>
        </paper></facts>"#;

    #[test]
    fn facts_are_expanded_per_nation_and_through_the_language_table() {
        let f = paper_facts(FACTS, "Rules");
        assert_eq!(f["RuleA"].shown, "Text a");
        assert_eq!(f["Bb-Cover"].text, "CoverBb.png");
        assert_eq!(f["Aa-Cities"].shown, "One\nDeux");
        assert_eq!(f["Home-Districts"].shown, "North\nSud");
        assert_eq!((f["Shown"].text.as_str(), f["Shown"].shown.as_str()), ("k", "Key"));
        assert_eq!(f["Empty"], FactValue::default());
        assert!(!f.contains_key("X") && !f.contains_key("Old"));
    }

    #[test]
    fn the_rule_table_numbers_the_rules_in_order() {
        let t = rule_table("RuleB;RuleA;");
        assert_eq!((t["Rule0"].as_str(), t["Rule1"].as_str(), t.len()), ("RuleB", "RuleA", 2));
    }
}
