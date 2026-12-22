//! The game core: plain Rust, no Bevy, no browser (docs/DESIGN.md).
//!
//! Milestone 0: the screen size and its whole-number fit to a window, the
//! fixed time step, and a test card. Milestone 1a: the start pack, pictures,
//! fonts, text layout, the software drawing of quads, and the font test
//! pages. Milestone 1b: the title screen as a still. Milestone 2: the
//! effects' ADPCM decoding, the volume rule and the sound test page.
//! Milestone 3a: the random generator, the audio layer (`app.aud`), input,
//! buttons, the drawn cursor and the title screen alive. Milestone 3b: the
//! game's screen changes with their fade, the settings and the settings
//! screen. Milestone 3c: the typing caption, the page player and the intro
//! screen. Milestone 4a: the general state machine, the game's date type and
//! the day screen at the start of day 1.

pub mod adpcm;
pub mod aud;
pub mod booth_env;
pub mod booth_paper;
pub mod bulletin;
pub mod button;
pub mod cyclers;
pub mod day;
pub mod day_papers;
pub mod days;
pub mod desk;
pub mod errors;
pub mod faces;
pub mod facts;
pub mod fade;
pub mod font;
pub mod game;
pub mod gdate;
pub mod haxemap;
pub mod input;
pub mod intro;
pub mod news;
pub mod num;
pub mod pause;
pub mod pack;
pub mod pages;
pub mod paper;
pub mod person;
pub mod picture;
pub mod rand;
pub mod raster;
pub mod reveal_text;
pub mod screen;
pub mod script;
pub mod seeds;
pub mod settings;
pub mod settings_screen;
pub mod sound;
pub mod soundtest;
pub mod stamp_bar;
pub mod stater;
pub mod stepper;
pub mod tabtree;
pub mod testcard;
pub mod text;
pub mod title;
pub mod values;
mod xmlscan;
