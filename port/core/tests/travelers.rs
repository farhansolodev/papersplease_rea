//! The first travelers of every story day for several master seeds, against
//! the Python reference (which agrees with the running game on the 44
//! travelers of its two test runs, docs/comparing-with-the-game.md):
//! everything about the person, the errors, every paper and fact, and the
//! booth generator's next number, which shows that just as many draws were
//! made. Needs two gitignored, game-derived inputs; with either missing the
//! test says so and passes without checking:
//!
//!     python -I scripts/build_assets/build_pack.py          -> build/assets/start.pack
//!     python -I scripts/reference/travelerdump.py extracted/art/assets extracted/previews/m5a/travelers.json

use std::collections::HashMap;
use std::path::Path;

use pp_core::booth_env::{BoothEnv, Run, World};
use pp_core::cyclers::FaceCycler;
use pp_core::faces::Face;
use pp_core::pack::Pack;
use pp_core::pages::Gallery;
use pp_core::seeds;

mod common;
use common::Json;

fn sum(bytes: &[u8]) -> i64 {
    bytes.iter().fold(0x811C_9DC5u32, |h, b| (h ^ *b as u32).wrapping_mul(0x0100_0193)) as i64
}

fn texts(v: &Json) -> Vec<String> {
    v.list().iter().map(|s| s.str().to_string()).collect()
}

/// One day compared; the number of travelers, or the first difference.
fn compare(world: &World, gallery: &Gallery, row: &Json) -> Result<usize, String> {
    let num = |v: &Json, k: &str| v.get(k).num().unwrap();
    let (master, day) = (num(row, "master") as i32, num(row, "day") as u32);
    let mut run = Run { faces: FaceCycler::new(master), names: World::names(gallery, master)? };
    let story = seeds::new_game_story_seed(master);
    let mut booth = BoothEnv::new(world, gallery, day, story, num(row, "format") as i32, HashMap::new(), &mut run)?;
    let travelers = row.get("travelers").list();
    for (n, want) in travelers.iter().enumerate() {
        let place = format!("master seed {master}, day {day}, traveler {}", n + 1);
        booth.next_traveler(&mut run).map_err(|e| format!("{place}: {e}"))?;
        let t = booth.traveler.clone().unwrap();
        let p = &t.person;
        let mut problems = Vec::new();
        let mut check = |what: &str, got: String, want: String| {
            if got != want {
                problems.push(format!("{what}: {got}\n      instead of {want}"));
            }
        };
        check("entry", t.spec.entry.clone(), want.get("entry").str().into());
        let mut vars: Vec<Vec<String>> = t.spec.vars.iter().map(|(k, v)| vec![k.clone(), v.clone()]).collect();
        vars.sort();
        check("variables", format!("{vars:?}"), format!("{:?}", want.get("vars").list().iter().map(texts).collect::<Vec<_>>()));
        check("papers", format!("{:?}", t.spec.papers), format!("{:?}", texts(want.get("papers"))));
        let answers: Vec<String> = t.spec.responses.iter().map(|r| r.params[1..].join(" ")).collect();
        check("answers", format!("{answers:?}"), format!("{:?}", texts(want.get("answers"))));
        let groups: Vec<Vec<String>> = t.spec.fact_groups.iter().map(|(g, f)| [vec![g.clone()], f.clone()].concat()).collect();
        check("groups", format!("{groups:?}"), format!("{:?}", want.get("groups").list().iter().map(texts).collect::<Vec<_>>()));
        let name = want.get("name").list();
        check(
            "name",
            format!("{} {} {}", p.name.first, p.name.last, p.name.male),
            format!("{} {} {}", name[0].str(), name[1].str(), name[2] == Json::Bool(true)),
        );
        check("face", p.face.to_string(), want.get("face").str().into());
        check("id number", p.id_number.clone(), want.get("id_number").str().into());
        check("prints", p.fingerprints.map(|f| f.to_string()).concat(), want.get("prints").str().into());
        check("contraband", p.contraband.clone(), want.get("contraband").str().into());
        check(
            "numbers",
            format!("{} {} {} {:?} {} {} {} {}", p.male, p.meta.age, p.meta.bmi, p.height_m, p.height_cm, p.weight, p.num_vaccines,
                p.criminal.map_or(-1, |c| c as i64)),
            format!("{} {} {} {:?} {} {} {} {}", want.get("male") == &Json::Bool(true), want.get("age").float(), num(want, "bmi"),
                want.get("height_m").float(), num(want, "height_cm"), num(want, "weight"), num(want, "vaccines"), num(want, "criminal")),
        );
        check("errors", format!("{:?}", t.errors), format!("{:?}", texts(want.get("errors"))));
        check("wrong facts", format!("{:?}", booth.invalid), format!("{:?}", texts(want.get("invalid"))));
        let mut confusing: Vec<&String> = booth.confusing.iter().collect();
        confusing.sort();
        check("confusing facts", format!("{confusing:?}"), format!("{:?}", texts(want.get("confusing"))));
        let mut wrong: Vec<&String> = booth.facts.keys().filter(|f| booth.wrong_because_of(f).is_some()).collect();
        wrong.sort();
        check("facts that count as wrong", format!("{wrong:?}"), format!("{:?}", texts(want.get("wrong"))));
        let desk: Vec<(String, f64)> = booth.papers.iter().map(|i| (i.id_with_index(), i.expiration)).collect();
        let want_desk: Vec<(String, f64)> =
            want.get("desk").list().iter().map(|i| (i.list()[0].str().to_string(), i.list()[1].float())).collect();
        check("desk", format!("{desk:?}"), format!("{want_desk:?}"));
        check("bribes", booth.bribe_money.to_string(), num(want, "bribe").to_string());
        let mut facts: Vec<Vec<String>> =
            booth.facts.iter().map(|(k, f)| vec![k.clone(), f.text.clone(), f.shown.clone().unwrap_or_default()]).collect();
        facts.sort();
        for (got, want) in facts.iter().zip(want.get("facts").list().iter().map(texts)) {
            check("fact", format!("{got:?}"), format!("{want:?}"));
        }
        check("number of facts", facts.len().to_string(), want.get("facts").list().len().to_string());
        check("the next random number", booth.rand.clone().next_int().to_string(), num(want, "next").to_string());
        let face = Face::new(gallery, &world.faces, &p.face)?;
        check("face picture", sum(&face.image.rgba).to_string(), num(want, "face_sum").to_string());
        if !problems.is_empty() {
            return Err(format!("{place} ({}):\n   {}", t.spec.entry, problems[..problems.len().min(8)].join("\n   ")));
        }
    }
    Ok(travelers.len())
}

#[test]
fn every_day_brings_the_travelers_of_the_reference() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (pack, want) = (root.join("build/assets/start.pack"), root.join("extracted/previews/m5a/travelers.json"));
    let (Ok(pack), Ok(want)) = (std::fs::read(&pack), std::fs::read_to_string(&want)) else {
        eprintln!("SKIPPED: {} or {} not found", pack.display(), want.display());
        return;
    };
    let gallery = Gallery::from_pack(&Pack::parse(pack).unwrap()).unwrap();
    let world = World::read(&gallery).unwrap();
    let want = Json::parse(&want);
    let rows = want.list();
    let cores = std::thread::available_parallelism().map_or(4, |n| n.get());
    let results: Vec<Result<usize, String>> = std::thread::scope(|s| {
        let (world, gallery) = (&world, &gallery);
        let jobs: Vec<_> = (0..cores)
            .map(|c| s.spawn(move || rows.iter().skip(c).step_by(cores).map(|r| compare(world, gallery, r)).collect::<Vec<_>>()))
            .collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
    });
    let wrong: Vec<&String> = results.iter().filter_map(|r| r.as_ref().err()).collect();
    assert!(wrong.is_empty(), "{} of {} days differ:\n{}", wrong.len(), rows.len(), wrong[..wrong.len().min(4)].iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
    eprintln!("{} travelers of {} days as in the reference", results.iter().flatten().sum::<usize>(), rows.len());
}
