//! Every story day's bulletin for 40 master seeds and the three date
//! formats, against the Python reference: the page mask, every fact and the
//! names of the headlines. Needs two gitignored, game-derived inputs; with
//! either missing the test says so and passes without checking:
//!
//!     python -I scripts/build_assets/build_pack.py          -> build/assets/start.pack
//!     python -I scripts/reference/daypapers.py extracted/art/assets --all extracted/previews/m4e/bulletins.json

use std::path::Path;

use pp_core::bulletin::bulletin;
use pp_core::days::DaysTable;
use pp_core::pack::Pack;
use pp_core::pages::Gallery;
use pp_core::settings::DATE_FORMATS;
use pp_core::{gdate, seeds, tabtree};

mod common;
use common::Json;

#[test]
fn every_day_says_what_the_reference_says() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (pack, want) = (root.join("build/assets/start.pack"), root.join("extracted/previews/m4e/bulletins.json"));
    let (Ok(pack), Ok(want)) = (std::fs::read(&pack), std::fs::read_to_string(&want)) else {
        eprintln!("SKIPPED: {} or {} not found", pack.display(), want.display());
        return;
    };
    let gallery = Gallery::from_pack(&Pack::parse(pack).unwrap()).unwrap();
    let table = DaysTable::parse(&gallery.data["Days.csv"]);
    let news = tabtree::parse(&gallery.data["News.txt"]).unwrap();
    let want = Json::parse(&want);
    let pairs = |v: &Json| -> Vec<(String, String)> {
        v.list().iter().map(|p| (p.list()[0].str().to_string(), p.list()[1].str().to_string())).collect()
    };
    for row in want.list() {
        let num = |k: &str| row.get(k).num().unwrap();
        let (master, day) = (num("master") as i32, num("day") as u32);
        let story = seeds::new_game_story_seed(master);
        let date = gdate::format(gdate::DAY1 + (day - 1) as f64, DATE_FORMATS[num("format") as usize].1);
        let text = |id: &str| gallery.strings.get(id).cloned();
        let got = bulletin(&table, &news, day, &date, &text, &mut seeds::news(day as i32, story)).unwrap();
        let what = format!("master seed {master}, day {day}");
        assert_eq!(got.mask, row.get("mask").str(), "{what}");
        let mut facts: Vec<(String, String)> = got.facts.into_iter().map(|(k, v)| (k, v.shown)).collect();
        facts.sort();
        assert_eq!(facts, pairs(row.get("facts")), "{what}");
        let mut renames: Vec<(String, String)> = got.renames.into_iter().collect();
        renames.sort();
        assert_eq!(renames, pairs(row.get("renames")), "{what}");
    }
    eprintln!("{} bulletins as in the reference", want.list().len());
}
