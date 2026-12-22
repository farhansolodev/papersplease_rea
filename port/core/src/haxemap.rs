//! Haxe's `StringMap` and `IntMap` as compiled into the game
//! (docs/haxe-maps.md), as scripts/reference/haxemap.py. The game walks some
//! of these tables, and the order of a walk (the bucket order) decides
//! random draws, so an ordinary map will not do there.

fn round_up(x: usize) -> usize {
    x.next_power_of_two()
}

/// `String.GetHashCode` of the compiled build, on UTF-16 code units.
fn dotnet_hash(text: &str) -> i32 {
    let units: Vec<u32> = text.encode_utf16().take_while(|&u| u != 0).map(u32::from).collect();
    let (mut a, mut b) = (5381u32, 5381u32);
    for pair in units.chunks(2) {
        a = a.wrapping_mul(33) ^ pair[0];
        if let Some(&second) = pair.get(1) {
            b = b.wrapping_mul(33) ^ second;
        }
    }
    a.wrapping_add(b.wrapping_mul(1_566_083_941)) as i32
}

/// The map's own mixing of it; 0 and 1 mark empty and deleted buckets.
fn haxe_hash(text: &str) -> i32 {
    let mut k = dotnet_hash(text);
    k = k.wrapping_add(0x7ED5_5D16).wrapping_add(k << 12);
    k = (k ^ 0xC761_C23Cu32 as i32) ^ (k >> 19);
    k = k.wrapping_add(0x1656_67B1).wrapping_add(k << 5);
    k = k.wrapping_add(0xD3A2_646Cu32 as i32) ^ (k << 9);
    k = k.wrapping_add(0xFD70_46C5u32 as i32).wrapping_add(k << 3);
    k = (k ^ 0xB55A_4F09u32 as i32) ^ (k >> 16);
    match k {
        0 => 2,
        1 => -1,
        k => k,
    }
}

const EMPTY: i32 = 0;
const DELETED: i32 = 1;

/// `haxe.ds.StringMap`. (No removal: the walks the game makes are of tables
/// that only grew.)
#[derive(Debug, Clone)]
pub struct StringMap<V> {
    hashes: Vec<i32>,
    slots: Vec<Option<(String, V)>>,
    size: usize,
    upper: usize,
}

impl<V> Default for StringMap<V> {
    fn default() -> Self {
        StringMap { hashes: Vec::new(), slots: Vec::new(), size: 0, upper: 0 }
    }
}

impl<V> StringMap<V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, key: &str, value: V) {
        if self.size >= self.upper {
            let n = self.hashes.len();
            self.resize(if self.size * 2 < n { n - 1 } else { n + 2 });
        }
        let mask = self.hashes.len() - 1;
        let h = haxe_hash(key);
        let mut i = h as usize & mask;
        let mut step = 0;
        while self.hashes[i] != EMPTY {
            if self.hashes[i] == h && self.slots[i].as_ref().is_some_and(|(k, _)| k == key) {
                self.slots[i] = Some((key.to_string(), value));
                return;
            }
            step += 1;
            i = (i + step) & mask;
        }
        self.hashes[i] = h;
        self.slots[i] = Some((key.to_string(), value));
        self.size += 1;
    }

    fn resize(&mut self, wanted: usize) {
        let n = round_up(wanted).max(4);
        let upper = n as f64 * 0.77 + 0.5;
        if self.size as f64 >= upper {
            return;
        }
        let mut new = vec![EMPTY; n];
        let old = self.hashes.len();
        if old < n {
            self.slots.resize_with(n, || None);
        }
        for j in 0..old {
            if self.hashes[j] == EMPTY || self.hashes[j] == DELETED {
                continue;
            }
            let mut h = self.hashes[j];
            let mut item = self.slots[j].take();
            self.hashes[j] = DELETED;
            // Each item moves to its new place and pushes out the one there.
            loop {
                let mut i = h as usize & (n - 1);
                let mut step = 0;
                while new[i] != EMPTY {
                    step += 1;
                    i = (i + step) & (n - 1);
                }
                new[i] = h;
                if i >= old || self.hashes[i] == EMPTY || self.hashes[i] == DELETED {
                    self.slots[i] = item;
                    break;
                }
                std::mem::swap(&mut self.slots[i], &mut item);
                h = self.hashes[i];
                self.hashes[i] = DELETED;
            }
        }
        self.slots.truncate(n);
        self.hashes = new;
        self.upper = upper as usize;
    }

    /// The items in the game's walking order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &V)> {
        self.slots.iter().flatten().map(|(k, v)| (k.as_str(), v))
    }

    pub fn into_values(self) -> impl Iterator<Item = V> {
        self.slots.into_iter().flatten().map(|(_, v)| v)
    }
}

/// The walking order of a `haxe.ds.IntMap` filled with `keys` (whole
/// numbers from 0, each once), in that order.
pub fn int_map_order(keys: &[usize]) -> Vec<usize> {
    let step = |key: usize, mask: usize| ((key >> 3) ^ (key << 3) | 1) & mask;
    let mut slots: Vec<Option<usize>> = Vec::new();
    let (mut size, mut upper) = (0usize, 0usize);
    for &key in keys {
        if size >= upper {
            // It only grows here: a table under half full is not made smaller
            // before its bound is reached.
            let n = round_up(slots.len() + 1).max(4);
            let old = std::mem::replace(&mut slots, vec![None; n]);
            upper = (n as f64 * 0.7 + 0.5) as usize;
            let mut live: Vec<bool> = old.iter().map(Option::is_some).collect();
            let mut held = old;
            for j in 0..held.len() {
                if !live[j] {
                    continue;
                }
                let mut key = held[j].unwrap();
                live[j] = false;
                loop {
                    let mut i = key & (n - 1);
                    while slots[i].is_some() {
                        i = (i + step(key, n - 1)) & (n - 1);
                    }
                    slots[i] = Some(key);
                    if i >= held.len() || !live[i] {
                        break;
                    }
                    key = held[i].take().unwrap();
                    live[i] = false;
                }
            }
        }
        let mask = slots.len() - 1;
        let mut i = key & mask;
        while slots[i].is_some_and(|k| k != key) {
            i = (i + step(key, mask)) & mask;
        }
        if slots[i].is_none() {
            slots[i] = Some(key);
            size += 1;
        }
    }
    slots.into_iter().flatten().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks_as_the_reference_does() {
        // python: haxemap.StringMap / IntMap with the same keys.
        let mut m = StringMap::new();
        for k in ["Name", "IdNumber", "VaccineDates", "VaccineDrugs", "ExpirationDate", "Exists", "Visible"] {
            m.set(k, k.len());
        }
        m.set("Name", 99);
        let keys: Vec<&str> = m.iter().map(|(k, _)| k).collect();
        assert_eq!(keys, ["ExpirationDate", "IdNumber", "VaccineDrugs", "VaccineDates", "Visible", "Name", "Exists"]);
        assert_eq!(m.iter().find(|(k, _)| *k == "Name"), Some(("Name", &99)));
        assert_eq!(int_map_order(&[0, 3, 8, 9, 11, 12, 16]), [0, 3, 16, 8, 9, 11, 12]);
    }
}
