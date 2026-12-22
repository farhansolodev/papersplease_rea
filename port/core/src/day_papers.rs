//! The papers on the booth's desk at the start of a story day
//! (`BoothEngine.addNewEnvPapers`, `Booth.engine_onPapersAdded`) and which
//! of them lies on top. Since milestone 4e (docs/milestone-4.md, "4e");
//! scripts/reference/daypapers.py does the same.
//!
//! Not here yet: papers the traveler hands over (milestone 5), what is said
//! in the transcript.

use std::collections::HashMap;

use crate::aud::{AudioHost, Speaker};
use crate::booth_paper::{BoothPaper, PaperSpec};
use crate::bulletin::bulletin;
use crate::days::DaysTable;
use crate::desk::{Reveal, BULLETIN_DOCK, RULES_DOCK, TRANSCRIPT_DOCK};
use crate::facts::{paper_facts, rule_table};
use crate::gdate;
use crate::input::{EntId, Input};
use crate::pages::{Builder, Gallery};
use crate::paper::{read_papers, rulebook_page_mask};
use crate::seeds;
use crate::tabtree;

/// The papers' input identities count from here (the switch is 3, the
/// border's button 4).
const FIRST_ENT: EntId = 5;

/// What the papers of a day depend on.
pub struct DayInfo<'a> {
    pub day: u32,
    /// `Day/Rules`: each rule's name followed by `;`.
    pub rules: &'a str,
    pub confiscation: &'a str,
    pub story_seed: i32,
    /// The long form of the player's date format.
    pub date_format: &'a str,
}

/// The day's papers in drawing order: the last one is on top.
pub struct DayPapers {
    papers: Vec<BoothPaper>,
}

impl DayPapers {
    pub fn new(gallery: &mut Gallery, info: &DayInfo) -> Result<DayPapers, String> {
        let data = |name: &str| gallery.data.get(name).ok_or_else(|| format!("{name} is missing from the pack"));
        let (defs, sound_sets) = read_papers(data("Papers.xml")?);
        let facts_xml = data("Facts.xml")?;
        let mut rand = seeds::news(info.day as i32, info.story_seed);
        let date = gdate::format(gdate::DAY1 + (info.day - 1) as f64, info.date_format);
        let table = DaysTable::parse(data("Days.csv")?);
        let news = tabtree::parse(data("News.txt")?)?;
        let sheet = bulletin(&table, &news, info.day, &date, &|id| gallery.strings.get(id).cloned(), &mut rand)?;
        let none = HashMap::new();
        let rules_facts = paper_facts(facts_xml, "Rules");
        let rules_mask = rulebook_page_mask(facts_xml, info.rules, info.confiscation);
        let rule_names = rule_table(info.rules);

        let mut papers = Vec::new();
        // In the order of their names.
        for (i, (id, mask, facts, renames, dock, reveal, page_limit)) in [
            ("Bulletin", sheet.mask.as_str(), &sheet.facts, &sheet.renames, BULLETIN_DOCK, Reveal::OnDesk(120.0, 2.0), None),
            ("Rules", rules_mask.as_str(), &rules_facts, &rule_names, RULES_DOCK, Reveal::Docked, None),
            // As many pages as there are lines for; nobody has spoken yet.
            ("Transcript", "", &HashMap::new(), &none, TRANSCRIPT_DOCK, Reveal::Docked, Some(1)),
        ]
        .into_iter()
        .enumerate()
        {
            let def = defs.iter().find(|p| p.id == id).cloned().ok_or_else(|| format!("no {id} paper in Papers.xml"))?;
            let sounds = sound_sets.get(&def.sounds).cloned().unwrap_or_default();
            let spec = PaperSpec { ent: FIRST_ENT + i as EntId, def, mask: mask.to_string(), page_limit, dock, reveal, sounds };
            papers.push(BoothPaper::new(gallery, spec, facts, renames)?);
        }
        let mut out = DayPapers { papers };
        for id in ["Rules", "Bulletin"] {
            let at = out.papers.iter().position(|p| p.id() == id).unwrap();
            out.to_top(at);
        }
        Ok(out)
    }

    /// The papers in drawing order.
    pub fn papers(&self) -> &[BoothPaper] {
        &self.papers
    }

    /// `DeskItem.moveDepthToTop` (no paper is being printed yet).
    fn to_top(&mut self, at: usize) {
        let paper = self.papers.remove(at);
        self.papers.push(paper);
    }

    pub fn update(&mut self, dt: f64, tick: u64, speaker: &mut Speaker, audio: &mut dyn AudioHost) {
        for paper in &mut self.papers {
            paper.desk.update(dt, tick, speaker, audio);
        }
    }

    /// The topmost paper is asked first. One that is pressed or let go moves
    /// to the top; the papers under it are still asked (`Trunk.treeReact`).
    pub fn react(&mut self, input: &mut Input, speaker: &mut Speaker, audio: &mut dyn AudioHost) {
        for at in (0..self.papers.len()).rev() {
            let on_top = at + 1 == self.papers.len();
            if self.papers[at].react(on_top, input, speaker, audio) {
                self.to_top(at);
            }
        }
    }

    pub(crate) fn draw(&self, b: &mut Builder, gallery: &Gallery) {
        for paper in &self.papers {
            paper.desk.draw(b, gallery);
        }
    }
}
