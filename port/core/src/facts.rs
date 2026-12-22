//! The facts a paper is made with (`Facts.xml`'s `<paper>` elements,
//! docs/facts-xml-format.md): each fact's written value, with the lists the
//! file only names filled in. scripts/reference/factlib.py does the same.
//! Since milestone 4d, for the rulebook's rule texts and region pages.
//!
//! Not here yet: what makes a fact invalid, citations, expiry ranges.

use std::collections::HashMap;

use crate::xmlscan::tags;

/// One fact's value: `text` names a picture or is compared with other
/// facts, `shown` is what a page prints (they differ only when the file
/// gives a `loc`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FactValue {
    pub text: String,
    pub shown: String,
}

/// The facts of the paper `paper_id`, by fact id. A fact with `[NATIONS]`
/// in its id stands for one fact per nation; `[ISSUINGCITIES]` in its
/// value is that nation's cities and `[DISTRICTS]` the districts, each name
/// through the language table, one per line.
pub fn paper_facts(facts_xml: &str, paper_id: &str) -> HashMap<String, FactValue> {
    let mut nations: Vec<(String, Vec<String>)> = Vec::new();
    let mut districts: Vec<String> = Vec::new();
    let mut names: HashMap<String, String> = HashMap::new();
    let mut written: Vec<(String, String, Option<String>)> = Vec::new();
    let mut inside = false;
    for tag in tags(facts_xml) {
        let get = |k: &str| tag.attr(k).unwrap_or("").to_string();
        match tag.name.as_str() {
            "nation" => nations.push((get("name"), get("cities").split(';').map(str::to_string).collect())),
            "district" => districts.push(get("val")),
            "loc" => {
                names.insert(get("id"), get("val"));
            }
            "paper" => inside = tag.attr("id") == Some(paper_id),
            "fact" if inside => written.push((get("id"), get("val"), tag.attr("loc").map(str::to_string))),
            _ => {}
        }
    }
    let lines = |list: &[String]| {
        list.iter().map(|n| names.get(n).unwrap_or(n).as_str()).collect::<Vec<_>>().join("\n")
    };
    let mut out = HashMap::new();
    for (id, val, loc) in written {
        let mut add = |id: String, text: String| {
            let shown = loc.clone().unwrap_or_else(|| text.clone());
            out.insert(id, FactValue { text, shown });
        };
        if id.contains("[NATIONS]") {
            for (nation, cities) in &nations {
                add(
                    id.replace("[NATIONS]", nation),
                    val.replace("[ISSUINGCITIES]", &lines(cities)).replace("[NATIONS]", nation),
                );
            }
        } else if val.contains("[DISTRICTS]") {
            add(id, val.replace("[DISTRICTS]", &lines(&districts)));
        } else {
            add(id, val);
        }
    }
    out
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
