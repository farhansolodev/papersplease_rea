//! The person behind a traveler (the `play.day.Traveler` constructor;
//! docs/traveler-build.md), as scripts/reference/person.py. Since milestone
//! 5a1.

use crate::cyclers::{FaceCycler, FaceSpec, NameCycler};
use crate::faces::{Face, FaceLib, FaceMeta};
use crate::pages::Gallery;
use crate::rand::{pick, Rand};
use crate::script::{Spec, StoryDay};
use crate::values::{fingerprints, id_number, Name};

#[derive(Debug, Clone)]
pub struct Person {
    pub male: bool,
    pub name: Name,
    pub face: FaceSpec,
    pub meta: FaceMeta,
    pub id_number: String,
    pub fingerprints: [u8; 5],
    pub height_m: f64,
    pub height_cm: i64,
    /// In kilograms.
    pub weight: i64,
    pub num_vaccines: usize,
    pub contraband: String,
    /// The wanted criminal they are.
    pub criminal: Option<usize>,
    /// The error they come with, which being nobody's criminal can end.
    pub error: Option<String>,
}

/// `app.Num.lerpScale`.
pub fn lerp_scale(v: f64, from: (f64, f64), to: (f64, f64)) -> f64 {
    (v.min(from.1).max(from.0) - from.0) / (from.1 - from.0) * (to.1 - to.0) + to.0
}

fn weight(bmi: i64, height: f64, male: bool) -> i64 {
    let base = (bmi as f64 * height * height).trunc();
    let factor = if male { lerp_scale(base, (60.0, 100.0), (1.3, 1.0)) } else { lerp_scale(base, (40.0, 100.0), (1.0, 0.8)) };
    (base * factor) as i64
}

/// What people are made with.
pub struct PersonMaker<'a> {
    pub gallery: &'a Gallery,
    pub faces: &'a FaceLib,
    pub contraband: &'a [String],
}

impl PersonMaker<'_> {
    /// `error` is the id of the error chosen for the traveler.
    pub fn make(
        &self,
        spec: &Spec,
        error: Option<&str>,
        day: &StoryDay,
        rand: &mut Rand,
        cycler: &mut FaceCycler,
        names: &mut NameCycler,
    ) -> Result<Person, String> {
        let num_vaccines = if rand.next_float() <= 0.5 { 3 } else { 2 };
        let contraband = match spec.var("contrabandTypes") {
            Some(c) => c.to_string(),
            None => pick(rand, self.contraband).cloned().unwrap_or_default(),
        };
        let mut face = spec.var("face").map(|f| FaceSpec::from_text(rand, f));
        let mut male = spec.var("gender") == Some("M");
        let mut error = error.map(str::to_string);
        let mut criminal = None;
        let is = |e: &Option<String>, what: &str| e.as_ref().is_some_and(|e| e.contains(what));
        let confusing = is(&error, "Traveler-ConfusingGender");
        let mut other_name = false;
        if confusing {
            other_name = rand.next_float() > 0.5;
        } else if is(&error, "Traveler-Criminal") {
            criminal = day.pick_criminal(rand, &spec.entry, male, spec.var("genderForced") == Some("YES"));
            error = criminal.map(|i| format!("Bulletin-Criminal{i}"));
            if let Some(i) = criminal {
                face = Some(day.criminals[i].face);
                male = day.criminals[i].face.male;
            }
        }
        let face = match face {
            Some(f) => f,
            // A confusing traveler has a face of the other gender.
            None if confusing => loop {
                let f = cycler.next(!male);
                if self.faces.meta(&f).confusing {
                    break f;
                }
            },
            None => cycler.next(male),
        };
        let meta = self.faces.meta(&face);
        let pixels = Face::new(self.gallery, self.faces, &face)?;

        let name_male = male != other_name;
        let (mut first, mut last) = names.next(name_male);
        if let Some(given) = spec.var("name") {
            let mut parts = given.split('-');
            if let Some(f) = parts.next().filter(|p| !p.is_empty()) {
                first = f.to_string();
            }
            if let Some(l) = parts.next().filter(|p| !p.is_empty()) {
                last = l.to_string();
            }
        }
        let id_number = spec.var("idNumber").map(str::to_string).unwrap_or_else(|| id_number(rand));
        let fingerprints = fingerprints(rand);
        let height_m = pixels.height_in_metres() - rand.next_float() * 0.1;
        Ok(Person {
            male,
            name: Name { male: name_male, first, last },
            face,
            meta,
            id_number,
            fingerprints,
            height_m,
            height_cm: (height_m * 100.0 + 0.5).floor() as i64,
            weight: weight(meta.bmi, height_m, male),
            num_vaccines,
            contraband,
            criminal,
            error,
        })
    }
}

/// The kinds of contraband (`Bodies.xml`), without the bomb.
pub fn contraband_types(bodies_xml: &str) -> Vec<String> {
    crate::xmlscan::tags(bodies_xml)
        .iter()
        .filter(|t| t.name == "contra")
        .filter_map(|t| t.attr("type"))
        .filter(|t| *t != "bomb")
        .map(str::to_string)
        .collect()
}
