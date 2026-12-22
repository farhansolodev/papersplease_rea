//! The booth's stamp bar on desktop (`play.day.booth.StampBar`, `Stamp`,
//! `BarPiecesEnt`): it slides out over the desk, and its two stamps press
//! down. Since milestone 4f (docs/milestone-4.md, "4f");
//! scripts/reference/stampbar.py does the same.
//!
//! Not here yet: what the ink does to a page (no paper takes ink before
//! milestone 5: [`StampBar::take_inks`] says where each ink would land), the
//! reason stamp and its button (later days), switching the bar off.

use crate::aud::{AudioHost, Speaker};
use crate::input::{Cursor, EntId, Input};
use crate::pages::{Builder, Gallery};
use crate::stater::{Curve, Host, Stater, Value, When};

const BOOTH_Y: f64 = 103.0;
/// `Layout.stampBar`, `Layout.stampBarEdgeGrace`.
const BAR: (f64, f64) = (570.0, 24.0);
const EDGE_GRACE: f64 = 10.0;
/// How much of the closed bar shows.
const SHOWN: f64 = 10.0;
/// The stamp in the bar, up and down; its foot in the stamp; its handle
/// when pressed.
const UP_Y: f64 = -19.0;
const DOWN_Y: f64 = -4.0;
const FOOT_Y: f64 = 20.0;
const HANDLE_DOWN: f64 = 10.0;
/// How long a stamp stays down, in seconds.
const PRESSED: f64 = 1.0;
/// Input identities (the papers' count from 5; no booth has that many).
const BAR_ENT: EntId = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StampKind {
    Approved,
    Denied,
}

/// An ink picture put down: its top left corner on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ink {
    pub kind: StampKind,
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum StampProp {
    Y,
    HandleY,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum StampFunc {
    DownSound,
    UpSound,
    ApplyInk,
}

struct StampCtx<'a> {
    y: &'a mut f64,
    handle_y: &'a mut f64,
    inked: &'a mut bool,
    speaker: &'a mut Speaker,
    audio: &'a mut dyn AudioHost,
}

impl Host<StampProp, StampFunc> for StampCtx<'_> {
    fn get(&self, prop: StampProp) -> Value {
        Value::Num(match prop {
            StampProp::Y => *self.y,
            StampProp::HandleY => *self.handle_y,
        })
    }

    fn set(&mut self, prop: StampProp, value: Value) {
        let Value::Num(v) = value else { return };
        match prop {
            StampProp::Y => *self.y = v,
            StampProp::HandleY => *self.handle_y = v,
        }
    }

    fn run(&mut self, func: StampFunc) {
        match func {
            StampFunc::DownSound => drop(self.speaker.play("stamp-down", self.audio)),
            StampFunc::UpSound => drop(self.speaker.play("stamp-up", self.audio)),
            StampFunc::ApplyInk => *self.inked = true,
        }
    }
}

/// A picture's index and size.
#[derive(Clone, Copy)]
struct Pic {
    image: usize,
    w: f64,
    h: f64,
}

pub struct Stamp {
    kind: StampKind,
    ent: EntId,
    /// Its place across the bar.
    x: f64,
    foot: Pic,
    handle: Pic,
    handle_x: f64,
    /// Where its ink lands, down from the bar's top.
    ink_y: f64,
    stater: Stater<StampProp, StampFunc>,
    pub y: f64,
    pub handle_y: f64,
}

impl Stamp {
    fn new(gallery: &Gallery, kind: StampKind, ent: EntId, x: f64, speaker: &mut Speaker, audio: &mut dyn AudioHost) -> Result<Stamp, String> {
        let name = match kind {
            StampKind::Approved => "Approved",
            StampKind::Denied => "Denied",
        };
        let foot = pic(gallery, &format!("StampBot{name}.png"))?;
        let handle = pic(gallery, "StampTop.png")?;
        let ink = pic(gallery, &format!("Ink{name}.png"))?;
        let mut stater = Stater::new();
        stater
            .add("up")
            .interp(0.2)
            .func(When::AtInterp(0.2), StampFunc::UpSound)
            .target_part(StampProp::HandleY, Value::Num(0.0), Curve::Linear, (0.0, 0.5))
            .target_part(StampProp::Y, Value::Num(UP_Y), Curve::Linear, (0.5, 1.0));
        stater
            .add("down")
            .interp(0.1)
            .duration(PRESSED, "up")
            .func(When::AtInterp(0.1), StampFunc::DownSound)
            .func(When::AtInterp(0.6), StampFunc::ApplyInk)
            .target_part(StampProp::HandleY, Value::Num(HANDLE_DOWN), Curve::Linear, (0.5, 1.0))
            .target_part(StampProp::Y, Value::Num(DOWN_Y), Curve::Linear, (0.0, 0.5));
        let mut stamp = Stamp {
            kind,
            ent,
            x,
            foot,
            handle,
            handle_x: ((foot.w - handle.w) * 0.5).floor(),
            ink_y: foot.h + DOWN_Y + FOOT_Y - ink.h - 2.0,
            stater,
            y: 0.0,
            handle_y: 0.0,
        };
        // At once; its `stamp-up` falls in the screen change's frame, which
        // drops one-shot sounds.
        stamp.go("up", true, speaker, audio);
        Ok(stamp)
    }

    fn go(&mut self, state: &str, instant: bool, speaker: &mut Speaker, audio: &mut dyn AudioHost) {
        let mut inked = false;
        let mut ctx = StampCtx { y: &mut self.y, handle_y: &mut self.handle_y, inked: &mut inked, speaker, audio };
        self.stater.go(state, instant, &mut ctx);
    }

    /// `up` or `down`.
    pub fn state(&self) -> &'static str {
        self.stater.current()
    }

    /// One frame; true when its ink lands in it.
    fn update(&mut self, dt: f64, speaker: &mut Speaker, audio: &mut dyn AudioHost) -> bool {
        let mut inked = false;
        let mut ctx = StampCtx { y: &mut self.y, handle_y: &mut self.handle_y, inked: &mut inked, speaker, audio };
        self.stater.step(dt, &mut ctx);
        inked
    }

    fn react(&mut self, bar_x: f64, input: &mut Input, speaker: &mut Speaker, audio: &mut dyn AudioHost) {
        let (x, y) = (bar_x + self.x, BOOTH_Y + BAR.1 + self.y);
        let Some(p) = input.pointer_over(self.ent, &[x, y, self.foot.w, self.foot.h + FOOT_Y]) else { return };
        let (lx, ly) = (p.pos.0 - x, p.pos.1 - y);
        let on = |px: f64, py: f64, pic: Pic| px <= lx && lx < px + pic.w && py <= ly && ly < py + pic.h;
        if !on(self.handle_x, self.handle_y, self.handle) && !on(0.0, FOOT_Y, self.foot) {
            return;
        }
        p.set_cursor(Cursor::Hand);
        if p.just_down {
            p.capture(self.ent);
            if self.state() != "down" {
                self.go("down", false, speaker, audio);
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum BarProp {
    X,
    TakesInput,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum BarFunc {
    OpenSound,
    CloseSound,
    /// On leaving either state.
    InputOff,
}

struct BarCtx<'a> {
    x: &'a mut f64,
    takes_input: &'a mut bool,
    speaker: &'a mut Speaker,
    audio: &'a mut dyn AudioHost,
}

impl Host<BarProp, BarFunc> for BarCtx<'_> {
    fn get(&self, prop: BarProp) -> Value {
        match prop {
            BarProp::X => Value::Num(*self.x),
            BarProp::TakesInput => Value::Bool(*self.takes_input),
        }
    }

    fn set(&mut self, prop: BarProp, value: Value) {
        match (prop, value) {
            (BarProp::X, Value::Num(x)) => *self.x = x,
            (BarProp::TakesInput, Value::Bool(b)) => *self.takes_input = b,
            _ => {}
        }
    }

    fn run(&mut self, func: BarFunc) {
        match func {
            BarFunc::OpenSound => drop(self.speaker.play("stampbar-open", self.audio)),
            BarFunc::CloseSound => drop(self.speaker.play("stampbar-close", self.audio)),
            BarFunc::InputOff => *self.takes_input = false,
        }
    }
}

pub struct StampBar {
    stater: Stater<BarProp, BarFunc>,
    /// The bar's left edge.
    pub x: f64,
    pub takes_input: bool,
    top: Pic,
    mid: Pic,
    bottom: Pic,
    stamps: [Stamp; 2],
    inks: Vec<Ink>,
}

fn pic(gallery: &Gallery, file: &str) -> Result<Pic, String> {
    let image = gallery.picture(file).ok_or_else(|| format!("{file} is missing from the pack"))?;
    let p = &gallery.pictures[image];
    Ok(Pic { image, w: p.width as f64, h: p.height as f64 })
}

impl StampBar {
    /// Made with the booth, closed at once.
    pub fn new(gallery: &Gallery, speaker: &mut Speaker, audio: &mut dyn AudioHost) -> Result<StampBar, String> {
        let top = pic(gallery, "StampBarTop.png")?;
        let stamps = [
            Stamp::new(gallery, StampKind::Approved, BAR_ENT + 1, 160.0, speaker, audio)?,
            Stamp::new(gallery, StampKind::Denied, BAR_ENT + 2, 40.0, speaker, audio)?,
        ];
        let mut stater = Stater::new();
        stater
            .add("open")
            .interp(0.75)
            .func(When::Enter, BarFunc::OpenSound)
            .func(When::Exit, BarFunc::InputOff)
            .target(BarProp::X, Value::Num(BAR.0 - top.w), Curve::Bounceback(0.1, 1))
            .target(BarProp::TakesInput, Value::Bool(true), Curve::Step(0.25));
        stater
            .add("closed")
            .interp(0.6)
            .func(When::Enter, BarFunc::CloseSound)
            .func(When::Exit, BarFunc::InputOff)
            .target(BarProp::X, Value::Num(BAR.0 - SHOWN), Curve::Bounceback(0.05, 1))
            .target(BarProp::TakesInput, Value::Bool(true), Curve::Step(0.5));
        let mut bar = StampBar {
            stater,
            x: 0.0,
            takes_input: true,
            top,
            mid: pic(gallery, "StampBarMid.png")?,
            bottom: pic(gallery, "StampBarBot.png")?,
            stamps,
            inks: Vec::new(),
        };
        bar.go("closed", true, speaker, audio);
        Ok(bar)
    }

    fn go(&mut self, state: &str, instant: bool, speaker: &mut Speaker, audio: &mut dyn AudioHost) {
        self.stater.go(state, instant, &mut BarCtx { x: &mut self.x, takes_input: &mut self.takes_input, speaker, audio });
    }

    /// `open` or `closed`.
    pub fn state(&self) -> &'static str {
        self.stater.current()
    }

    /// The stamp of a kind, for the tests.
    pub fn stamp(&self, kind: StampKind) -> &Stamp {
        self.stamps.iter().find(|s| s.kind == kind).unwrap()
    }

    /// The inks put down since the last call.
    pub fn take_inks(&mut self) -> Vec<Ink> {
        std::mem::take(&mut self.inks)
    }

    /// The bar, then its stamps, with the game's clock.
    pub fn update(&mut self, dt: f64, speaker: &mut Speaker, audio: &mut dyn AudioHost) {
        self.stater.step(dt, &mut BarCtx { x: &mut self.x, takes_input: &mut self.takes_input, speaker, audio });
        for s in &mut self.stamps {
            if s.update(dt, speaker, audio) {
                // Stamp.applyInk: 2 pixels in from the stamp's left edge.
                let x = (self.x + s.x + 2.0).floor() as i32;
                self.inks.push(Ink { kind: s.kind, x, y: (BOOTH_Y + BAR.1 + s.ink_y).floor() as i32 });
            }
        }
    }

    /// Whether a point of the bar opens or closes it: its middle piece, its
    /// top piece where the picture is not empty; beside the pieces (its edge
    /// on the screen is widened) at their height.
    fn hit(&self, x: f64, y: f64, gallery: &Gallery) -> bool {
        let pieces = self.top.h + self.mid.h;
        if !(0.0..self.top.w).contains(&x) {
            return (0.0..pieces).contains(&y);
        }
        if (0.0..self.top.h).contains(&y) {
            return gallery.pictures[self.top.image].texel(x as u32, y as u32)[3] != 0;
        }
        (self.top.h..pieces).contains(&y)
    }

    /// The stamps are asked first, the last one before the other.
    pub fn react(&mut self, gallery: &Gallery, input: &mut Input, speaker: &mut Speaker, audio: &mut dyn AudioHost) {
        if !self.takes_input {
            return;
        }
        for s in self.stamps.iter_mut().rev() {
            s.react(self.x, input, speaker, audio);
        }
        let left = self.x.min(crate::screen::WIDTH as f64 - EDGE_GRACE);
        let rect = [left, BOOTH_Y + BAR.1, 10_000.0, self.top.h + self.mid.h + self.bottom.h];
        let Some(p) = input.pointer_over(BAR_ENT, &rect) else { return };
        if !self.hit(p.pos.0 - self.x, p.pos.1 - BOOTH_Y - BAR.1, gallery) {
            return;
        }
        p.set_cursor(Cursor::Hand);
        if p.just_down {
            p.capture(BAR_ENT);
            let to = if self.state() == "open" { "closed" } else { "open" };
            self.go(to, false, speaker, audio);
        }
    }

    /// The top and bottom pieces, the stamps, then the middle piece over the
    /// stamps' feet.
    pub(crate) fn draw(&self, b: &mut Builder) {
        let (x, y) = (self.x, BOOTH_Y + BAR.1);
        let mut put = |p: Pic, x: f64, y: f64| b.part(p.image, x, y, [0, 0, p.w as i32, p.h as i32]);
        put(self.top, x, y);
        put(self.bottom, x, y + self.top.h + self.mid.h);
        for s in &self.stamps {
            put(s.foot, x + s.x, y + s.y + FOOT_Y);
            put(s.handle, x + s.x + s.handle_x, y + s.y + s.handle_y);
        }
        put(self.mid, x, y + self.top.h);
    }
}
