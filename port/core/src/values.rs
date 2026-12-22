//! What makes a value on a paper wrong (docs/value-helpers.md): other names,
//! changed letters, other numbers and fingerprints; and upper case as the
//! game writes it. As scripts/reference/values.py. Since milestone 5a1.

use std::collections::HashMap;

use crate::cyclers::NameCycler;
use crate::haxemap::{int_map_order, StringMap};
use crate::rand::{pick, Rand};

/// Letters that are taken for each other, besides the language's own.
const LIKE_LETTERS: &str = "aeiou,iuy,pgq,lj,ck,bh";
const ID_LETTERS: &[u8] = b"0123456789ABCDEFGHJKLMNPQRSTUVWX";

/// `Uppercaser`: `UpperCase.txt`, a letter's code and what it becomes.
#[derive(Debug, Clone, Default)]
pub struct Uppercaser(HashMap<char, String>);

impl Uppercaser {
    pub fn parse(text: &str) -> Uppercaser {
        let line = |l: &str| {
            let (code, upper) = l.trim().split_once(' ').filter(|(_, u)| !u.contains(' '))?;
            Some((char::from_u32(u32::from_str_radix(code.strip_prefix("0x")?, 16).ok()?)?, upper.to_string()))
        };
        Uppercaser(text.split('\n').filter_map(line).collect())
    }

    pub fn upper(&self, text: &str) -> String {
        let mut out = String::new();
        for c in text.chars() {
            match self.0.get(&c) {
                Some(u) => out.push_str(u),
                None => out.push(c),
            }
        }
        out
    }
}

/// The part of `data.Lang` that changes words.
#[derive(Debug, Clone, Default)]
pub struct WordChanger {
    /// Sets of letters that look alike, in the game's hash order.
    sets: Vec<Vec<char>>,
}

impl WordChanger {
    /// `own` is the language's list (`env_typochars`).
    pub fn new(own: &str, upper: &Uppercaser) -> WordChanger {
        let all = format!("{own},{LIKE_LETTERS}");
        let mut table = StringMap::new();
        for list in [all.clone(), upper.upper(&all)] {
            for set in crate::script::split_and_trim(&list, ',') {
                let mut letters: Vec<char> = set.chars().collect();
                letters.sort_unstable();
                table.set(&letters.iter().collect::<String>(), letters);
            }
        }
        WordChanger { sets: table.into_values().collect() }
    }

    /// `makeAlias`: one letter changed into one like it; a word without such
    /// a letter loses one instead.
    pub fn alias(&self, rand: &mut Rand, word: &str) -> String {
        let letters: Vec<char> = word.chars().collect();
        let sets_of = |i: usize| -> Vec<&Vec<char>> { self.sets.iter().filter(|s| s.contains(&letters[i])).collect() };
        let places: Vec<usize> = (0..letters.len()).filter(|&i| !sets_of(i).is_empty()).collect();
        if places.is_empty() {
            return self.typo(rand, word);
        }
        let order = int_map_order(&places);
        let at = pick(rand, &order).copied().unwrap_or(0);
        let sets = sets_of(at);
        let Some(set) = pick(rand, &sets).copied() else { return self.typo(rand, word) };
        let mut out = letters.clone();
        while out[at] == letters[at] {
            out[at] = pick(rand, set).copied().unwrap_or(letters[at]);
        }
        out.into_iter().collect()
    }

    /// `makeTypo`: one letter left out, not the first nor beside a hyphen, a
    /// full stop or a space.
    pub fn typo(&self, rand: &mut Rand, word: &str) -> String {
        let mut letters: Vec<char> = word.chars().collect();
        let free = |i: usize| letters.get(i).is_none_or(|c| !"-. ".contains(*c));
        let mut at = 0;
        for _ in 0..10_000 {
            let i = rand.next_float() * (((letters.len() as f64 - 1.0) - 0.0001) - 1.0) + 1.0;
            at = i.max(0.0) as usize;
            if free(at) && (at == 0 || free(at - 1)) {
                break;
            }
        }
        if at < letters.len() {
            letters.remove(at);
        }
        letters.into_iter().collect()
    }
}

/// `data.TravelerName`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    /// Which list new names come from.
    pub male: bool,
    pub first: String,
    pub last: String,
}

impl Name {
    /// `getFormatted`.
    pub fn formatted(&self, layout: Option<&str>) -> String {
        let Name { first, last, .. } = self;
        match layout.unwrap_or("") {
            "Last, First" => format!("{last}, {first}"),
            "FIRST LAST" => format!("{first} {last}").to_uppercase(),
            "LAST,/FIRST" => format!("{last},\n{first}").to_uppercase(),
            "FIRST/LAST" => format!("{first}\n{last}").to_uppercase(),
            _ => format!("{first} {last}"),
        }
    }

    /// `getRandomInvalidated`: another first name, last name or both.
    pub fn other(&self, names: &mut NameCycler, rand: &mut Rand) -> Name {
        loop {
            let r = rand.next_float();
            let mut n = self.clone();
            if r < 0.75 {
                n.first = names.next(self.male).0;
            }
            if !(0.5..0.75).contains(&r) {
                n.last = names.next(self.male).1;
            }
            if n != *self {
                return n;
            }
        }
    }

    /// `getRandomAlias`: a letter of the first or the last name changed; a
    /// woman may have another last name instead.
    pub fn alias(&self, names: &mut NameCycler, words: &WordChanger, rand: &mut Rand) -> Name {
        let mut n = self.clone();
        let r = rand.next_float();
        if !self.male && r >= 0.666 {
            n.last = names.next(false).1;
        } else if r < if self.male { 0.5 } else { 0.333 } {
            n.first = words.alias(rand, &self.first);
        } else {
            n.last = words.alias(rand, &self.last);
        }
        n
    }
}

/// Ten letters and digits, five and five; ten draws.
pub fn id_number(rand: &mut Rand) -> String {
    let half = |rand: &mut Rand| -> String { (0..5).filter_map(|_| pick(rand, ID_LETTERS)).map(|&b| b as char).collect() };
    let first = half(rand);
    first + "-" + &half(rand)
}

/// `invalidateIdNumber`: one character replaced by the one of a new number.
pub fn wrong_id_number(rand: &mut Rand, number: &str) -> String {
    let (old, new): (Vec<char>, Vec<char>) = (number.chars().collect(), id_number(rand).chars().collect());
    loop {
        let i = (old.len() as f64 * rand.next_float()) as usize;
        if new.get(i) != old.get(i) {
            let mut out: Vec<char> = old[..i.min(old.len())].to_vec();
            out.extend(new.get(i));
            out.extend(old.iter().skip(i + 1));
            return out.into_iter().collect();
        }
    }
}

fn finger(rand: &mut Rand) -> u8 {
    (rand.next_float() * 10.0) as u8
}

/// Five fingerprints of ten kinds; neighbours in the two pairs differ.
pub fn fingerprints(rand: &mut Rand) -> [u8; 5] {
    let mut f = [0u8; 5].map(|_| finger(rand));
    while f[1] == f[2] {
        f[2] = finger(rand);
    }
    while f[3] == f[4] {
        f[4] = finger(rand);
    }
    f
}

/// Prints that differ from the real ones on every finger.
pub fn wrong_fingerprints(rand: &mut Rand, real: &[u8; 5]) -> [u8; 5] {
    let mut f = fingerprints(rand);
    for (new, old) in f.iter_mut().zip(real) {
        while new == old {
            *new = finger(rand);
        }
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_word_differs_in_one_letter() {
        let upper = Uppercaser::parse("0x0061 A\n0x0062 B\nbad line here\n");
        assert_eq!(upper.upper("abc"), "ABc");
        let words = WordChanger::new("", &upper);
        for seed in 0..50 {
            let mut r = Rand::new(seed);
            let a = words.alias(&mut r, "Grestin");
            assert_eq!(a.len(), 7);
            assert_eq!(a.chars().zip("Grestin".chars()).filter(|(x, y)| x != y).count(), 1, "{a}");
            let t = words.typo(&mut r, "East Grestin");
            assert_eq!((t.len(), &t[..1]), (11, "E"));
            assert!(t.contains(" G"), "neither the space nor the letter after it goes: {t}");
        }
        assert_eq!(words.alias(&mut Rand::new(1), "Xz").len(), 1, "no letter to change: one is left out");
    }

    #[test]
    fn wrong_numbers_and_prints_are_wrong() {
        for seed in 0..50 {
            let mut r = Rand::new(seed);
            let n = id_number(&mut r);
            let w = wrong_id_number(&mut r, &n);
            assert_eq!((n.len(), w.len()), (11, 11));
            assert_eq!(n.chars().zip(w.chars()).filter(|(a, b)| a != b).count(), 1);
            let f = fingerprints(&mut r);
            assert!(wrong_fingerprints(&mut r, &f).iter().zip(&f).all(|(a, b)| a != b));
        }
    }

    #[test]
    fn names_are_laid_out() {
        let n = Name { male: true, first: "Jo".into(), last: "Ka".into() };
        assert_eq!(n.formatted(Some("LAST,/FIRST")), "KA,\nJO");
        assert_eq!(n.formatted(None), "Jo Ka");
    }
}
