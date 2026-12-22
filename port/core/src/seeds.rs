//! From the master seed to a day's random generators
//! (docs/run-and-seeds.md), as scripts/reference/seeds.py. All sums wrap at
//! 32 bits.

use crate::rand::Rand;

/// The story seed a new game plays with: the start of the game draws one,
/// and starting a new game (like loading a save) draws the next.
pub fn new_game_story_seed(master: i32) -> i32 {
    let mut stories = Rand::new(master.wrapping_add(73));
    stories.next_int();
    stories.next_int()
}

/// The seed of a story day; its generators' seeds are counted from it.
pub fn day_seed(day: i32, story: i32) -> i32 {
    day.wrapping_mul(50).wrapping_add(story)
}

/// The generator the travelers' scripts draw from.
pub fn travelers(day: i32, story: i32) -> Rand {
    Rand::new(day_seed(day, story).wrapping_add(0x4000))
}

/// The booth's generator: the people, their papers and errors.
pub fn booth(day: i32, story: i32) -> Rand {
    Rand::new(day_seed(day, story).wrapping_sub(0x7FFF_F000))
}

/// The generator that fills up the day's news.
pub fn news(day: i32, story: i32) -> Rand {
    Rand::new(day_seed(day, story).wrapping_add(0x1000))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_second_story_seed_as_in_the_reference() {
        // python -I scripts/reference/seeds.py 12345 1 1: the second one.
        assert_eq!(new_game_story_seed(12345), 1_205_503_605);
        assert_eq!(day_seed(1, 1_733_897_152), 1_733_897_202);
    }
}
