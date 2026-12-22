//! Which face and which name the next random person gets (`data.FaceCycler`,
//! `data.NameCycler`; docs/traveler-build.md), as
//! scripts/reference/cyclers.py. Since milestone 5a1.
//!
//! Not here yet: a name position kept from an earlier visit (saving comes
//! in milestone 6).

use crate::rand::{Rand, ShuffledSequence};

pub const NUM_PALETTES: usize = 6;
/// Faces a random person's pieces come from (the sheets hold a few more).
pub const NUM_PIECES: usize = 20;

/// `data.FaceSpec`: which face each piece is cut from, the colours, and
/// whether every piece is mirrored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaceSpec {
    pub male: bool,
    pub shoulders: usize,
    pub head: usize,
    pub eyes: usize,
    pub nose_mouth: usize,
    pub palette: usize,
    pub flip: bool,
}

/// `Std.parseInt`: the whole number a text starts with, 0 without one.
pub fn parse_int(text: &str) -> i64 {
    let t = text.trim_start();
    let digits = t.strip_prefix(['-', '+']).unwrap_or(t);
    let end = digits.find(|c: char| !c.is_ascii_digit()).unwrap_or(digits.len());
    let value: i64 = digits[..end].parse().unwrap_or(0);
    if t.starts_with('-') { -value } else { value }
}

impl FaceSpec {
    /// `FaceSpec.fromString`: `M-3-7-12-1-2-0`; one draw for each part that
    /// is missing or `*`.
    pub fn from_text(rand: &mut Rand, text: &str) -> FaceSpec {
        let parts: Vec<&str> = text.split('-').collect();
        let given = |i: usize| parts.get(i).copied().filter(|p| *p != "*");
        let male = given(0).map(|p| p == "M").unwrap_or_else(|| rand.next_float() > 0.5);
        let mut number = |i: usize, count: usize| match given(i) {
            Some(p) => parse_int(p).max(0) as usize,
            None => (count as f64 * rand.next_float()) as usize,
        };
        let [shoulders, head, eyes, nose_mouth] = [1, 2, 3, 4].map(|i| number(i, NUM_PIECES));
        let palette = number(5, NUM_PALETTES);
        let flip = given(6).map(|p| parse_int(p) & 1 == 1).unwrap_or_else(|| rand.next_float() > 0.5);
        FaceSpec { male, shoulders, head, eyes, nose_mouth, palette, flip }
    }

    /// `FaceSpec.getInvalid`: every piece another one; four draws.
    pub fn invalid(&self, rand: &mut Rand) -> FaceSpec {
        let mut shift = |piece: usize| (((NUM_PIECES - 2) as f64 * rand.next_float() + 1.0) as usize + piece) % NUM_PIECES;
        let nose_mouth = shift(self.nose_mouth);
        let eyes = shift(self.eyes);
        let shoulders = shift(self.shoulders);
        let head = shift(self.head);
        FaceSpec { shoulders, head, eyes, nose_mouth, ..*self }
    }
}

impl std::fmt::Display for FaceSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let FaceSpec { male, shoulders, head, eyes, nose_mouth, palette, flip } = self;
        write!(f, "{}-{shoulders}-{head}-{eyes}-{nose_mouth}-{palette}-{}", if *male { "M" } else { "F" }, *flip as u8)
    }
}

/// One for the whole run of the game.
#[derive(Debug, Clone)]
pub struct FaceCycler {
    rand: Rand,
    male: [ShuffledSequence; 4],
    female: [ShuffledSequence; 4],
    palettes: ShuffledSequence,
}

impl FaceCycler {
    pub fn new(master: i32) -> FaceCycler {
        let pieces = |seed: i32| [0, 1, 2, 3].map(|k| ShuffledSequence::reshuffling(NUM_PIECES, seed.wrapping_add(k)));
        FaceCycler {
            rand: Rand::new(master),
            male: pieces(master.wrapping_add(1)),
            female: pieces(master.wrapping_add(2)),
            palettes: ShuffledSequence::reshuffling(NUM_PALETTES, master.wrapping_add(3)),
        }
    }

    pub fn next(&mut self, male: bool) -> FaceSpec {
        let pieces = if male { &mut self.male } else { &mut self.female };
        let [shoulders, head, eyes, nose_mouth] = [0, 1, 2, 3].map(|i| pieces[i].next());
        let palette = self.palettes.next();
        let flip = self.rand.next_float() > 0.5;
        FaceSpec { male, shoulders, head, eyes, nose_mouth, palette, flip }
    }
}

/// First and last names, one pair a line of `NamesM.txt` and `NamesF.txt`.
#[derive(Debug, Clone)]
pub struct NameCycler {
    male: (Vec<String>, ShuffledSequence),
    female: (Vec<String>, ShuffledSequence),
}

impl NameCycler {
    /// A new one, as on a first start with no kept position.
    pub fn new(names_m: &str, names_f: &str, master: i32) -> NameCycler {
        let list = |text: &str, seed: i32| {
            let lines: Vec<String> = text.split('\n').map(str::to_string).collect();
            let order = ShuffledSequence::new(lines.len(), seed);
            (lines, order)
        };
        NameCycler { male: list(names_m, master), female: list(names_f, master.wrapping_add(1)) }
    }

    pub fn next(&mut self, male: bool) -> (String, String) {
        let (lines, order) = if male { &mut self.male } else { &mut self.female };
        for _ in 0..1000 {
            let words: Vec<&str> = lines[order.next()].split(' ').collect();
            if let [first, last] = words[..] {
                return (first.to_string(), last.to_string());
            }
        }
        ("First".into(), "Last".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_face_text_draws_only_for_what_it_leaves_open() {
        let mut r = Rand::new(5);
        let spec = FaceSpec::from_text(&mut r, "M-3-7-12-1-2-1");
        assert_eq!(spec.to_string(), "M-3-7-12-1-2-1");
        assert_eq!(r.next_int(), Rand::new(5).next_int(), "no draw");
        let open = FaceSpec::from_text(&mut r, "F-*-7");
        assert!(!open.male && open.head == 7 && open.shoulders < NUM_PIECES);
        let other = spec.invalid(&mut r);
        assert!(other.head != 7 && other.eyes != 12 && other.shoulders != 3 && other.nose_mouth != 1);
    }

    #[test]
    fn reshuffling_goes_through_four_orders() {
        let mut s = ShuffledSequence::reshuffling(20, 9);
        let rounds: Vec<Vec<usize>> = (0..5).map(|_| (0..20).map(|_| s.next()).collect()).collect();
        assert_ne!(rounds[0], rounds[1]);
        assert_eq!(rounds[0], rounds[4]);
    }

    #[test]
    fn a_line_without_two_words_is_passed_over() {
        let mut n = NameCycler::new("One\nA B\n", "C D", 3);
        assert_eq!(n.next(true), ("A".into(), "B".into()));
        assert_eq!(n.next(false), ("C".into(), "D".into()));
    }
}
