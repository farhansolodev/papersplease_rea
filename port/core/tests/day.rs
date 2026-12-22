//! Plays the start of day 1 (milestones 4a to 4f) frame by frame through
//! the game and compares it with the Python reference's run: every frame's
//! booth and border states, whether the opening card shows and its exact y,
//! how many letters of the date are out, the booth button's look, the
//! shutter's state and openT, the switch's look, whether the game is paused,
//! the game clock; since 4c the cursor the parts chose; since 4e every
//! paper in drawing order with its place, placement, state, drag, shadow,
//! page and page stack; since 4f the stamp bar, its stamps and where their
//! ink lands; the frames on which the sounds start; 43 pictures byte for
//! byte. The reference's input, frame by
//! frame (the mouse's place and button, Escape: the shutter switch clicked,
//! Escape to pause, Escape to resume, the switch again, then the rulebook
//! dragged closed, opened on the desk, thrown, dragged back, clicked, then
//! opened again and turned through all its pages by its links, then the
//! bulletin and the transcript, then the stamp bar), is played as real mouse and key presses. Needs two gitignored, game-derived
//! inputs; with either missing the test says so and passes without checking:
//!
//!     python -I scripts/build_assets/build_pack.py          -> build/assets/start.pack
//!     python -I scripts/reference/boothscreen.py extracted/art/assets extracted/previews/m4f

use std::path::{Path, PathBuf};

use pp_core::aud::{AudioHost, SoundDefs};
use pp_core::desk::{Placement, State as DeskState};
use pp_core::game::{Game, GameScreen, Platform};
use pp_core::fade::State;
use pp_core::input::{Cursor, HostInput, Key};
use pp_core::pack::Pack;
use pp_core::pages::Gallery;
use pp_core::raster::Screen;
use pp_core::stamp_bar::StampKind;
use pp_core::settings::{Saved, Settings};
use pp_core::sound::Category;

mod common;
use common::Json;

const DT: f64 = 1.0 / 60.0;

#[derive(Default)]
struct Audio {
    started: Vec<String>,
}

impl AudioHost for Audio {
    fn start(&mut self, _: u32, _: Category, file: &str, _: bool, volume: f32) {
        // paper-totop plays paper-dragstart's recordings at volume 0.25.
        if file.starts_with("paper-dragstart") && volume < 0.5 {
            self.started.push(format!("paper-totop:{file}"));
        } else {
            self.started.push(file.to_string());
        }
    }
    fn stop(&mut self, _: u32) {}
    fn set_volume(&mut self, _: u32, _: f32) {}
    fn position(&mut self, _: u32) -> f64 {
        1.0
    }
    fn set_category_pause(&mut self, _: Category, _: bool) {}
    fn set_category_volume(&mut self, _: Category, _: f32) {}
}

struct Page;

impl Platform for Page {
    fn fullscreen(&mut self) -> bool {
        false
    }
    fn set_fullscreen(&mut self, _: bool) {}
    fn save_settings(&mut self, _: &Saved) {}
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// One frame as the game shows it: booth state, border state, card shown,
/// card y, letters shown, button look; shutter state, openT, switch look,
/// paused, the game clock, the booth's own clock.
type Frame = (String, String, bool, f64, usize, String, String, f64, String, bool, f64, f64);

/// One paper: id, x, y, placement, state, dragging, shadow, page, page
/// stack.
type Paper = (String, f64, f64, String, String, bool, bool, i64, Vec<i64>);
/// The papers in drawing order, and the cursor the parts chose (none while
/// paused).
type Desk = (Vec<Paper>, Option<String>);
/// The stamp bar: state, x, whether it takes input; Approved's and Denied's
/// state, y, handle y; how many inks so far, and the last one.
type Bar = (String, f64, bool, [(String, f64, f64); 2], usize, Option<(String, i64, i64)>);

const SOUNDS: [&str; 18] = [
    "stampbar-open",
    "stampbar-close",
    "stamp-down",
    "stamp-up",
    "paper-totop",
    "paper-dragstart",
    "paper-dragstop",
    "paper-turnpage",
    "text-reveal",
    "booth-intro",
    "border-ambient",
    "booth-ambient",
    "shutter-rise",
    "shutter-drop",
    "button-down",
    "button-up",
    "button-drop",
    "hover-up",
];

#[test]
fn the_start_of_day_one_plays_as_the_reference_does() {
    let pack_path = root().join("build/assets/start.pack");
    let out = root().join("extracted/previews/m4f");
    let Ok(bytes) = std::fs::read(&pack_path) else {
        eprintln!("SKIPPED: {} not found", pack_path.display());
        return;
    };
    let Ok(timeline) = std::fs::read_to_string(out.join("timeline.json")) else {
        eprintln!("SKIPPED: {} not found", out.join("timeline.json").display());
        return;
    };
    let timeline = Json::parse(&timeline);
    let pack = Pack::parse(bytes).unwrap();
    let mut gallery = Gallery::from_pack(&pack).unwrap();
    let defs = SoundDefs::parse(std::str::from_utf8(pack.get("data/Sounds.xml").unwrap()).unwrap()).unwrap();
    let mut game = Game::new_day(defs, Settings::new(true, None));
    game.master_seed = timeline.get("master").num().unwrap() as i32;
    let (mut audio, mut page) = (Audio::default(), Page);
    let snapshots: Vec<(String, i64)> = match timeline.get("snapshots") {
        Json::Obj(items) => items.iter().map(|(k, v)| (k.clone(), v.num().unwrap())).collect(),
        _ => panic!(),
    };
    let want_frames = timeline.get("frames").list();
    let host: Vec<(f64, f64, bool, bool)> = timeline
        .get("input")
        .list()
        .iter()
        .map(|e| {
            let v = e.list();
            (v[0].float(), v[1].float(), v[2] == Json::Bool(true), v[3] == Json::Bool(true))
        })
        .collect();
    assert_eq!(host.len(), want_frames.len(), "the reference's input, one per frame");

    let mut frames: Vec<Frame> = Vec::new();
    let mut desk: Vec<Desk> = Vec::new();
    let mut bars: Vec<Bar> = Vec::new();
    let mut sounds: Vec<(i64, String)> = Vec::new();
    let mut checked = 0;
    for frame in 1..=want_frames.len() as i64 {
        let before = audio.started.len();
        let (mx, my, down, escape) = host[frame as usize - 1];
        let mut input = HostInput { mouse_valid: true, mouse: (mx, my), left_down: down, ..HostInput::default() };
        input.keys[Key::Escape as usize] = escape;
        game.step(&input, DT, &mut gallery, &mut audio, &mut page).unwrap();
        for file in &audio.started[before..] {
            for id in SOUNDS {
                if file.starts_with(id) && sounds.last() != Some(&(frame, id.to_string())) {
                    sounds.push((frame, id.to_string()));
                }
            }
        }
        let GameScreen::Day(day) = game.screen() else { panic!("frame {frame}: not on the day screen") };
        let (shown, y) = day.card();
        let (shutter, open_t) = day.shutter();
        frames.push((
            day.booth_state().into(),
            day.border_state().into(),
            shown,
            y,
            day.shown(),
            day.button_look().into(),
            shutter.into(),
            open_t,
            day.switch_look().into(),
            game.change_state() == State::Paused,
            game.time(),
            day.booth_time(),
        ));
        let paused = game.change_state() == State::Paused;
        let papers = day.papers().papers().iter().map(|p| {
            let d = &p.desk;
            let placement = match d.placement {
                Placement::Outer => "OUTER",
                Placement::Inner => "INNER",
            };
            let state = match d.state {
                DeskState::Revealing => "REVEALING",
                DeskState::Normal => "NORMAL",
            };
            let stack = p.stack().iter().map(|&p| p as i64).collect();
            (p.id().into(), d.pos.0, d.pos.1, placement.into(), state.into(), d.dragging, d.shadow, p.page() as i64, stack)
        });
        let cursor = game.input.pointer.cursor.filter(|_| !paused).map(|c| match c {
            Cursor::Arrow => "ARROW".to_string(),
            Cursor::Hand => "HAND".to_string(),
        });
        desk.push((papers.collect(), cursor));
        let (bar, inks) = day.stamp_bar();
        let stamp = |kind| {
            let s = bar.stamp(kind);
            (s.state().to_string(), s.y, s.handle_y)
        };
        let last = inks.last().map(|i| (format!("{:?}", i.kind), i.x as i64, i.y as i64));
        let stamps = [stamp(StampKind::Approved), stamp(StampKind::Denied)];
        bars.push((bar.state().into(), bar.x, bar.takes_input, stamps, inks.len(), last));
        for (name, at) in &snapshots {
            if *at == frame {
                let want = std::fs::read(out.join(format!("{name}.rgba"))).unwrap();
                let mut screen = Screen::new();
                for q in day.quads(&gallery) {
                    screen.draw(&q, &gallery.pictures);
                }
                let differing = screen.pixels.iter().zip(&want).filter(|(a, b)| a != b).count();
                assert_eq!(differing, 0, "{name} (frame {frame}): {differing} bytes differ from the reference");
                eprintln!("{name} (frame {frame}) is identical to the reference");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, snapshots.len());

    for (i, (got, f)) in frames.iter().zip(want_frames).enumerate() {
        let want: Frame = (
            f.get("booth").str().into(),
            f.get("border").str().into(),
            f.get("card") == &Json::Bool(true),
            f.get("card_y").float(),
            f.get("shown").num().unwrap() as usize,
            f.get("button").str().into(),
            f.get("shutter").str().into(),
            f.get("open_t").float(),
            f.get("switch").str().into(),
            f.get("paused") == &Json::Bool(true),
            f.get("time").float(),
            f.get("booth_time").float(),
        );
        assert_eq!(got, &want, "frame {}", i + 1);
        let want_papers = f.get("papers").list().iter().map(|p| {
            let v = p.list();
            let yes = |i: usize| v[i] == Json::Bool(true);
            let stack = v[8].list().iter().map(|p| p.num().unwrap()).collect();
            (v[0].str().into(), v[1].float(), v[2].float(), v[3].str().into(), v[4].str().into(), yes(5), yes(6), v[7].num().unwrap(), stack)
        });
        let cursor = match f.get("cursor") {
            Json::Str(c) => Some(c.clone()),
            _ => None,
        };
        assert_eq!(desk[i], (want_papers.collect(), cursor), "the papers and the cursor, frame {}", i + 1);
        let b = f.get("bar").list();
        let stamp = |at: usize| (b[at].str().to_string(), b[at + 1].float(), b[at + 2].float());
        let inks = b[9].list();
        let last = inks.last().map(|i| (i.list()[0].str().to_string(), i.list()[1].num().unwrap(), i.list()[2].num().unwrap()));
        let want_bar: Bar = (b[0].str().into(), b[1].float(), b[2] == Json::Bool(true), [stamp(3), stamp(6)], inks.len(), last);
        assert_eq!(bars[i], want_bar, "the stamp bar, frame {}", i + 1);
    }
    let GameScreen::Day(day) = game.screen() else { unreachable!() };
    assert_eq!(day.start_intro().map(i64::from), timeline.get("start_intro").num(), "the frame of start-intro");

    // The sounds: the reference lists one entry per letter's text-reveal;
    // a frame counts once here (no frame has two letters at 0.04 s each).
    let mut want_sounds: Vec<(i64, String)> =
        timeline.get("sounds").list().iter().map(|s| (s.get("frame").num().unwrap(), s.get("id").str().to_string())).collect();
    want_sounds.sort();
    want_sounds.dedup();
    sounds.sort();
    assert_eq!(sounds, want_sounds, "the frames the sounds start on");
    eprintln!("{} frames, {} sound starts, start-intro on frame {:?}: as the reference", frames.len(), sounds.len(), day.start_intro());
}
