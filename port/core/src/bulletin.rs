//! What the day's bulletin says (`BoothEnv.addBulletinForDay` and the
//! bulletin part of the `Day` constructor; docs/papers-on-desk.md), as
//! scripts/reference/daypapers.py. Since milestone 4e.
//!
//! Not here yet: the criminals' page, endless mode's bulletin, headlines
//! that yesterday's travelers caused.

use std::collections::HashMap;

use crate::days::DaysTable;
use crate::facts::FactValue;
use crate::news::day_news;
use crate::rand::Rand;
use crate::tabtree::Node;

const SPLIT: &str = "{SPLITHERE}";
const NOTICE: &str = "[NOTICE]";
const PAGES_NOTE: &str = "[PAGESNOTE]";
/// The value that stands for the Ministry of Admission's faded seal.
pub const EMBLEM: &str = "BulletinEmblem";

#[derive(Debug, Default)]
pub struct Bulletin {
    pub facts: HashMap<String, FactValue>,
    /// `News0`, ... to the fact of the headline in that place.
    pub renames: HashMap<String, String>,
    pub mask: String,
}

/// `StringUtil.toPronounCase`: the first letter, and each after a space, in
/// upper case.
fn pronoun_case(text: &str) -> String {
    let mut up = true;
    text.chars()
        .map(|c| {
            let out = if up { c.to_ascii_uppercase() } else { c };
            up = c == ' ';
            out
        })
        .collect()
}

/// The bulletin of story day `day`. `date` is the day written in the long
/// form, `text` gives a text of `Text.xml`, `rand` is the day's news
/// generator.
pub fn bulletin(
    table: &DaysTable,
    news: &Node,
    day: u32,
    date: &str,
    text: &dyn Fn(&str) -> Option<String>,
    rand: &mut Rand,
) -> Result<Bulletin, String> {
    let day = day.to_string();
    let mut out = Bulletin::default();
    let mut set = |fact: String, value: String| {
        out.facts.insert(fact, FactValue { text: value.clone(), shown: value });
    };
    set("NowDate".into(), date.to_string());

    let mut body = table.cell(&day, "BULLETIN0").to_string();
    let second = table.cell(&day, "BULLETIN1");
    if !second.is_empty() {
        body = body + SPLIT + second;
    }
    let mut pages: Vec<String> = Vec::new();
    if !body.is_empty() {
        let (template, content) = match body.strip_prefix(NOTICE) {
            Some(rest) => ("bulletin_notice", rest),
            None => ("bulletin_default", body.as_str()),
        };
        let template = text(template).ok_or_else(|| format!("text {template} is missing from the pack"))?;
        let whole = template.replace("$content", content).replace("$date", date);
        for (i, notice) in whole.split(SPLIT).enumerate() {
            if notice.contains(PAGES_NOTE) {
                set("PagesNote".into(), "BulletinPagesNote.png".into());
            }
            set(format!("Notice{i}"), notice.replace(PAGES_NOTE, ""));
            pages.push(format!("notice{i}"));
        }
    }
    // The seal goes on the last notice page (with none, on a page -1 that
    // nothing shows).
    set(format!("Emblem{}", pages.len() as i64 - 1), EMBLEM.into());
    pages.extend(table.cell(&day, "BPAGES").split(' ').filter(|p| !p.is_empty()).map(str::to_string));

    let ids: Vec<String> =
        table.cell(&day, "NEWS").split('\n').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect();
    let articles = day_news(news, &ids, rand)?;
    if !articles.is_empty() {
        pages.push("news".into());
    }
    for (i, article) in articles.iter().enumerate() {
        let fact = article.fact.clone().unwrap_or_default();
        if let Some(line) = article.bulletin_text() {
            set(fact.clone(), line.to_string());
        }
        out.renames.insert(format!("News{i}"), fact);
    }
    for (i, page) in pages.iter().enumerate() {
        set(format!("PageNumber{}", pronoun_case(page)), format!("{}/{}", i + 1, pages.len()));
    }
    out.mask = pages.join("-");
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tabtree;

    #[test]
    fn pages_are_split_named_and_numbered() {
        let table = DaysTable::parse("DAY,1\nBULLETIN0,[NOTICE]One[PAGESNOTE]\nBULLETIN1,Two\nBPAGES,xtut ytut\nNEWS,\"A\nB\nC\"\n");
        let news = tabtree::parse("A\n\t* Head\nB\n\t- Low\n").unwrap();
        let text = |id: &str| (id == "bulletin_notice").then(|| "N $date: $content.".to_string());
        let b = bulletin(&table, &news, 1, "D", &text, &mut Rand::new(1)).unwrap();
        let f = |k: &str| b.facts.get(k).map(|v| v.shown.as_str());
        assert_eq!(b.mask, "notice0-notice1-xtut-ytut-news");
        assert_eq!((f("Notice0"), f("Notice1")), (Some("N D: One"), Some("Two.")));
        assert_eq!(f("PagesNote"), Some("BulletinPagesNote.png"));
        assert_eq!((f("Emblem0"), f("Emblem1")), (None, Some(EMBLEM)));
        assert_eq!((f("PageNumberXtut"), f("PageNumberNews")), (Some("3/5"), Some("5/5")));
        assert_eq!(f(&b.renames["News0"]), Some("Head"));
        assert_eq!(f(&b.renames["News1"]), Some("Low"));
    }
}
