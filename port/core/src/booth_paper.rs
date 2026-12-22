//! A paper of the booth with its pages (`play.day.booth.Paper`): the desk
//! item (`desk.rs`) showing one page at a time, the links that turn its
//! pages, and the page stack. Since milestone 4d, for the rulebook; since
//! 4e also the bulletin and the transcript (docs/milestone-4.md, "4d" and
//! "4e"; docs/page-layout.md);
//! scripts/reference/rulebook.py does the same.
//!
//! Every page the paper has is laid out when it is made. The game lays a
//! page out each time it is turned to; the result is the same for a page
//! with nothing random on it, as all pages of these three are.
//!
//! Not here yet: the links the booth handles itself (other words starting
//! with `#`; these three have none).

use std::collections::HashMap;

use crate::aud::{AudioHost, Speaker};
use crate::desk::{DeskPaper, DeskPics, Dock, Reveal};
use crate::facts::FactValue;
use crate::input::{EntId, Input};
use crate::pages::Gallery;
use crate::paper::{layout, mark_picture, mark_positions, Nav, PaperDef, Placed, SoundSet};

/// A page laid out: its picture, its drag shadow, its size, its marks.
struct Leaf {
    page: usize,
    shadow: usize,
    size: (f64, f64),
    placed: Vec<Placed>,
}

/// What a link asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Turn {
    /// Nothing, and no sound: a page the paper has not.
    Silent,
    /// The turning sound, but no page to go to.
    Sound,
    /// The turning sound, then this page.
    To(usize),
}

/// `Paper.followLink`: what `link` does on page `at`.
fn turn_for(nav: &Nav, at: usize, stack: &[usize], link: &str) -> Turn {
    let found = |page: Option<usize>| page.map_or(Turn::Sound, Turn::To);
    match link {
        "#next" => found(nav.next_index(at)),
        // With no page before that the paper has, page 0 is asked for (and
        // shows the first page there is); on page 0 nothing.
        "#prev" => found(nav.prev_index(at).or((at > 0).then_some(0))),
        "#home" => Turn::To(0),
        "#back" => found(stack.len().checked_sub(2).map(|i| stack[i])),
        _ if link.starts_with('#') => Turn::Silent,
        _ => match nav.existing_page_id(link) {
            None => Turn::Silent,
            Some(id) => found(nav.paper.pages.iter().position(|p| p.id == id)),
        },
    }
}

/// The page `setPage(index)` shows: kept inside the paper, then forward to
/// the first page the paper has (its last page if none follows).
fn page_shown(nav: &Nav, index: usize) -> usize {
    let last = nav.paper.pages.len() - 1;
    let index = index.min(last);
    (index..last).find(|&i| nav.has_page(i)).unwrap_or(last)
}

/// The page stack after turning to `index`: page 0 starts it again, a page
/// already in it cuts it back to that page, another is added.
fn stack_after(stack: &mut Vec<usize>, index: usize) {
    if index == 0 {
        stack.clear();
    }
    if let Some(at) = stack.iter().position(|&p| p == index) {
        stack.truncate(at + 1);
    } else {
        stack.push(index);
    }
}

/// What a paper is made from, besides its facts.
pub struct PaperSpec {
    pub ent: EntId,
    pub def: PaperDef,
    /// Its page mask (`PageMask`; empty: every page).
    pub mask: String,
    /// The transcript's page count.
    pub page_limit: Option<usize>,
    pub dock: Dock,
    pub reveal: Reveal,
    pub sounds: SoundSet,
}

pub struct BoothPaper {
    pub desk: DeskPaper,
    def: PaperDef,
    mask: String,
    page_limit: Option<usize>,
    /// The laid-out pages, by page number (none for a page it has not).
    leaves: Vec<Option<Leaf>>,
    page: usize,
    stack: Vec<usize>,
    turn_sound: Option<String>,
}

impl BoothPaper {
    /// The `Paper` constructor for a docking paper: its pages laid out, the
    /// first one set. `rename` gives the fact a mark's fact id stands for
    /// (the day's rule table, the news).
    pub fn new(
        gallery: &mut Gallery,
        spec: PaperSpec,
        facts: &HashMap<String, FactValue>,
        rename: &HashMap<String, String>,
    ) -> Result<BoothPaper, String> {
        let PaperSpec { ent, def, mask, page_limit, dock, reveal, sounds } = spec;
        if def.pages.is_empty() {
            return Err(format!("the paper {} has no page", def.id));
        }
        let outer_file = format!("papers/{}", def.outer.as_deref().unwrap_or(""));
        let outer = gallery.picture(&outer_file).ok_or_else(|| format!("{outer_file} is missing from the pack"))?;
        let outer_size = (gallery.pictures[outer].width as f64, gallery.pictures[outer].height as f64);
        let nav = Nav { paper: &def, mask: mask.clone(), page_limit };
        let first = page_shown(&nav, 0);
        let mut leaves = Vec::with_capacity(def.pages.len());
        for index in 0..def.pages.len() {
            let wanted = nav.has_page(index) || index == first;
            leaves.push(if wanted { Some(make_leaf(gallery, &nav, index, facts, rename)?) } else { None });
        }
        let leaf = leaves[first].as_ref().unwrap();
        let pics = DeskPics { outer, page: leaf.page, shadow: leaf.shadow };
        let turn_sound = sounds.turn_page.clone();
        let desk = DeskPaper::new(ent, outer_size, leaf.size, dock, reveal, pics, leaf.placed.clone(), sounds);
        let mut stack = Vec::new();
        stack_after(&mut stack, first);
        Ok(BoothPaper { desk, def, mask, page_limit, leaves, page: first, stack, turn_sound })
    }

    /// Its id in `Papers.xml`.
    pub fn id(&self) -> &str {
        &self.def.id
    }

    fn nav(&self) -> Nav<'_> {
        Nav { paper: &self.def, mask: self.mask.clone(), page_limit: self.page_limit }
    }

    /// The open page's number in `Papers.xml` (0 is the first).
    pub fn page(&self) -> usize {
        self.page
    }

    /// The page stack `#back` steps through.
    pub fn stack(&self) -> &[usize] {
        &self.stack
    }

    fn set_page(&mut self, index: usize) {
        let index = page_shown(&self.nav(), index);
        // `page_shown` can end on a last page the mask leaves out, which is
        // not laid out: the page then stays (no paper has such a mask).
        let Some(leaf) = &self.leaves[index] else { return };
        self.page = index;
        stack_after(&mut self.stack, index);
        self.desk.set_inner(leaf.size, leaf.page, leaf.shadow, leaf.placed.clone());
    }

    /// `DeskItem.react`, then `Paper.onClick` for a click on a mark. True
    /// when the paper moves to the top of the papers.
    pub fn react(&mut self, on_top: bool, input: &mut Input, speaker: &mut Speaker, audio: &mut dyn AudioHost) -> bool {
        let reaction = self.desk.react(on_top, input, speaker, audio);
        if let Some(link) = reaction.clicked.and_then(|mark| self.desk.placed[mark].link.clone()) {
            self.follow(&link, speaker, audio);
        }
        reaction.to_top
    }

    fn follow(&mut self, link: &str, speaker: &mut Speaker, audio: &mut dyn AudioHost) {
        let turn = turn_for(&self.nav(), self.page, &self.stack, link);
        if turn == Turn::Silent {
            return;
        }
        if let Some(sound) = &self.turn_sound {
            speaker.play(sound, audio);
        }
        if let Turn::To(index) = turn {
            self.set_page(index);
        }
    }
}

/// One page as `Paper.setPage` makes it: a copy of the page picture with
/// its marker pixels painted over, its marks, and the drag shadow (the page
/// in black wherever it is not transparent).
fn make_leaf(
    gallery: &mut Gallery,
    nav: &Nav,
    index: usize,
    facts: &HashMap<String, FactValue>,
    rename: &HashMap<String, String>,
) -> Result<Leaf, String> {
    let (paper, page) = (nav.paper, &nav.paper.pages[index]);
    let file = format!("papers/{}", page.image);
    let source = gallery.picture(&file).ok_or_else(|| format!("{file} is missing from the pack"))?;
    let mut picture = gallery.pictures[source].clone();
    let positions = mark_positions(page, &mut picture, &mut || 0.0);
    let fact = |id: &str| facts.get(rename.get(id).map_or(id, String::as_str));
    let mut pictures = Vec::with_capacity(page.marks.len());
    for mark in &page.marks {
        pictures.push(mark_picture(gallery, mark, &|id| fact(id).map(|f| f.text.clone()))?);
    }
    let text = |id: &str| fact(id).map(|f| f.shown.clone()).unwrap_or_default();
    let placed = layout(paper, index, &positions, nav, gallery, &text, &pictures, false)?;
    let size = (picture.width as f64, picture.height as f64);
    let mut shadow = picture.clone();
    for px in shadow.rgba.chunks_exact_mut(4) {
        if px[3] != 0 {
            px.copy_from_slice(&[0, 0, 0, 255]);
        }
    }
    let page = gallery.made_picture(&format!("{}-page-{index}", paper.id), |_| Ok(picture))?;
    let shadow = gallery.made_picture(&format!("{}-shadow-{index}", paper.id), |_| Ok(shadow))?;
    Ok(Leaf { page, shadow, size, placed })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paper::read_papers;

    fn paper() -> PaperDef {
        let xml = r#"<papers><paper id="P" outer="O.png">
            <page id="a" image="x"/><page id="b" image="x"/><page id="c" image="x"/>
            <page id="d" image="x"/><page id="e" image="x"/></paper></papers>"#;
        read_papers(xml).0.remove(0)
    }

    #[test]
    fn links_turn_to_the_pages_the_paper_has() {
        let def = paper();
        let nav = Nav { paper: &def, mask: "a-b-d-".into(), page_limit: None };
        assert_eq!(turn_for(&nav, 1, &[0, 1], "#next"), Turn::To(3));
        assert_eq!(turn_for(&nav, 3, &[0, 3], "#prev"), Turn::To(1));
        assert_eq!(turn_for(&nav, 3, &[0, 3], "#home"), Turn::To(0));
        assert_eq!(turn_for(&nav, 0, &[0], "b"), Turn::To(1));
        assert_eq!(turn_for(&nav, 0, &[0], "c,d"), Turn::To(3));
        // A sound with no page to go to; and nothing at all.
        assert_eq!(turn_for(&nav, 3, &[0, 3], "#next"), Turn::Sound);
        assert_eq!(turn_for(&nav, 0, &[0], "#prev"), Turn::Sound);
        assert_eq!(turn_for(&nav, 0, &[0], "#back"), Turn::Sound);
        assert_eq!(turn_for(&nav, 0, &[0], "c"), Turn::Silent);
        assert_eq!(turn_for(&nav, 0, &[0], "#other"), Turn::Silent);
    }

    #[test]
    fn back_goes_to_the_page_before_in_the_stack() {
        let def = paper();
        let nav = Nav { paper: &def, mask: String::new(), page_limit: None };
        let mut stack = Vec::new();
        for page in [0, 2, 4, 1] {
            stack_after(&mut stack, page);
        }
        assert_eq!(stack, [0, 2, 4, 1]);
        assert_eq!(turn_for(&nav, 1, &stack, "#back"), Turn::To(4));
        stack_after(&mut stack, 4);
        assert_eq!(stack, [0, 2, 4]);
        assert_eq!(turn_for(&nav, 4, &stack, "#back"), Turn::To(2));
        stack_after(&mut stack, 0);
        assert_eq!(stack, [0]);
    }

    #[test]
    fn a_page_the_paper_has_not_gives_the_next_one() {
        let def = paper();
        let nav = Nav { paper: &def, mask: "b-d-".into(), page_limit: None };
        assert_eq!(page_shown(&nav, 0), 1);
        assert_eq!(page_shown(&nav, 2), 3);
        assert_eq!(page_shown(&nav, 99), 4);
        assert_eq!(turn_for(&nav, 1, &[1], "#prev"), Turn::To(0)); // and shows page 1 again
    }
}
