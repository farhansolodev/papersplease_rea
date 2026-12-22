//! How a face is put together from the pieces of four drawn faces
//! (`data.FacePiece`, `data.Face`, `data.FaceLib`; docs/faces.md), as
//! scripts/reference/faces.py. Since milestone 5a1, which needs a face's
//! height for the person's; the picture itself is shown later.
//!
//! Each drawn face has a second picture, the key: its colours say which
//! pixels belong to the eyes, the nose and mouth, the head and the
//! shoulders, and seven white dots mark places to line the pieces up by.
//!
//! Not here yet: the faces of the documents (sheets ending in `d`).

use std::collections::HashMap;

use crate::cyclers::{parse_int, FaceSpec};
use crate::pages::Gallery;
use crate::picture::{Affine, Picture};
use crate::xmlscan::tags;

const PIECE: (u32, u32) = (150, 120);
const PER_SHEET: usize = 4;

type Rgba = [u8; 4];
const CLEAR: Rgba = [0; 4];
const FACE_DARK: Rgba = [0x3D, 0x50, 0x43, 255];
const FACE_MID: Rgba = [0x84, 0x8A, 0x6B, 255];
const CLOTHES: Rgba = [0x55, 0x1B, 0x18, 255];

const KEY_EYE0: Rgba = [0, 0x80, 0, 255];
const KEY_EYE1: Rgba = [0, 0xFF, 0, 255];
const KEY_MOUTH0: Rgba = [0, 0, 0x80, 255];
const KEY_MOUTH1: Rgba = [0, 0, 0xFF, 255];
const KEY_EYE_AND_MOUTH: Rgba = [0, 0xFF, 0xFF, 255];
const KEY_HEAD_AND_SHOULDERS: Rgba = [0xFF, 0, 0, 255];
const KEY_SHOULDERS: Rgba = [0, 0, 0, 255];
const KEY_DOT: Rgba = [255; 4];

const LOWEST: f64 = 1.0;
/// `Face`'s metres for a pixel, as its bits.
const METRES_PER_PIXEL: f64 = f64::from_bits(0x3F82_9E41_29E4_129F);
const WIDEST_HEAD: f64 = 1.05;

/// The dots in reading order.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Dot {
    Eye0,
    Eye1,
    Nose,
    Mouth,
    Chin,
    Shoulder0,
    Shoulder1,
}

const DOTS: [Dot; 7] = [Dot::Eye0, Dot::Eye1, Dot::Nose, Dot::Mouth, Dot::Chin, Dot::Shoulder0, Dot::Shoulder1];

type Point = (f64, f64);

fn middle(p: Point, q: Point) -> Point {
    ((q.0 - p.0) * 0.5 + p.0, (q.1 - p.1) * 0.5 + p.1)
}

/// A drawn face cut down to one piece, with its dots.
struct Piece {
    image: Picture,
    dots: [Point; 7],
}

impl Piece {
    /// Cuts face `index` from its sheet and decides each pixel by its key:
    /// `keep` gets the pixel's colour, its key and, for a white dot, which
    /// one it is, and gives the colour to keep.
    fn cut(gallery: &Gallery, male: bool, index: usize, keep: impl Fn(Rgba, Rgba, Option<Dot>) -> Rgba) -> Result<Piece, String> {
        let sheet = format!("faces/Sheet{}{}", if male { "M" } else { "F" }, index / PER_SHEET);
        let get = |file: String| gallery.picture(&file).map(|i| &gallery.pictures[i]).ok_or_else(|| format!("{file} is missing from the pack"));
        let (colors, keys) = (get(format!("{sheet}.png"))?, get(format!("{sheet}p.png"))?);
        let at = (index % PER_SHEET) as u32;
        let (left, top) = (at % 2 * PIECE.0, at / 2 * PIECE.1);
        let mut image = Picture::filled(PIECE.0, PIECE.1, CLEAR);
        let mut dots = Vec::with_capacity(7);
        for y in 0..PIECE.1 {
            for x in 0..PIECE.0 {
                let key = keys.texel(left + x, top + y);
                let dot = if key == KEY_DOT { DOTS.get(dots.len()).copied() } else { None };
                if dot.is_some() {
                    dots.push((x as f64, y as f64));
                }
                image.set(x, y, keep(colors.texel(left + x, top + y), key, dot));
            }
        }
        let dots = dots.try_into().map_err(|_| format!("face {index} of {sheet} has no seven dots"))?;
        Ok(Piece { image, dots })
    }

    fn dot(&self, d: Dot) -> Point {
        self.dots[d as usize]
    }

    /// The width between two dots.
    fn across(&self, a: Dot, b: Dot) -> f64 {
        (self.dot(a).0 - self.dot(b).0).abs()
    }

    /// `flipOnX`: mirrored about an upright line; what has no counterpart in
    /// the picture is cleared.
    fn mirror(&mut self, line: f64) {
        let (w, h) = (self.image.width as i64, self.image.height);
        let c = line.floor() as i64;
        let from = if (c as f64) < w as f64 * 0.5 { c..w } else { 0..c + 1 };
        for y in 0..h {
            for x in from.clone() {
                let other = 2 * c - x;
                let here = self.image.texel(x as u32, y);
                if (0..w).contains(&other) {
                    let there = self.image.texel(other as u32, y);
                    self.image.set(x as u32, y, there);
                    self.image.set(other as u32, y, here);
                } else {
                    self.image.set(x as u32, y, CLEAR);
                }
            }
        }
        for d in &mut self.dots {
            d.0 = -(d.0 - c as f64) + c as f64;
        }
        self.dots.swap(Dot::Eye0 as usize, Dot::Eye1 as usize);
    }
}

/// `Faces.xml` and the palette.
pub struct FaceLib {
    /// Each drawn face's attributes, by gender and number.
    faces: HashMap<(bool, usize), HashMap<String, String>>,
}

/// What the four pieces say about the person (`FaceLib.getMetadata`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FaceMeta {
    pub age: f64,
    pub bmi: i64,
    /// The face can pass for one of the other gender.
    pub confusing: bool,
}

impl FaceLib {
    pub fn parse(xml: &str) -> FaceLib {
        let mut faces = HashMap::new();
        let mut sheet = None;
        let mut at = 0;
        for tag in tags(xml) {
            match tag.name.as_str() {
                "sheet" => {
                    let id = tag.attr("id").unwrap_or("");
                    sheet = id.get(1..).and_then(|n| n.parse::<usize>().ok()).map(|n| (id.starts_with('M'), n));
                    at = 0;
                }
                "face" => {
                    if let Some((male, n)) = sheet {
                        faces.insert((male, n * PER_SHEET + at), tag.attrs.into_iter().collect());
                    }
                    at += 1;
                }
                _ => {}
            }
        }
        FaceLib { faces }
    }

    /// An attribute of a drawn face.
    pub fn attr(&self, male: bool, face: usize, name: &str) -> Option<&str> {
        self.faces.get(&(male, face))?.get(name).map(String::as_str)
    }

    pub fn meta(&self, s: &FaceSpec) -> FaceMeta {
        let attr = |face, name| self.attr(s.male, face, name).unwrap_or("");
        let number = |face, name| parse_int(attr(face, name)) as f64;
        let can = |face, what: &str| attr(face, "canbeconfusing").contains(what);
        FaceMeta {
            age: number(s.eyes, "age") * 0.5 + number(s.head, "age") * 0.3 + number(s.nose_mouth, "age") * 0.2,
            bmi: (number(s.head, "bmi") * 0.8 + number(s.shoulders, "bmi") * 0.2) as i64,
            confusing: can(s.head, "head") && can(s.eyes, "eyes") && can(s.nose_mouth, "mouth"),
        }
    }
}

/// A face as the traveler wears it.
pub struct Face {
    pub image: Picture,
    pub height_in_pixels: i64,
}

impl Face {
    /// The `Face` constructor.
    pub fn new(gallery: &Gallery, lib: &FaceLib, s: &FaceSpec) -> Result<Face, String> {
        let feature = |mine: [Rgba; 3], my_dots: &'static [Dot]| {
            move |color: Rgba, key: Rgba, dot: Option<Dot>| {
                let kept = if key == KEY_DOT { dot.is_some_and(|d| my_dots.contains(&d)) } else { mine.contains(&key) };
                if kept && color != FACE_MID { color } else { CLEAR }
            }
        };
        let mut shoulders = Piece::cut(gallery, s.male, s.shoulders, |color, key, _| match key {
            KEY_HEAD_AND_SHOULDERS | KEY_MOUTH0 | KEY_MOUTH1 | KEY_EYE_AND_MOUTH => CLOTHES,
            KEY_SHOULDERS => color,
            _ => CLEAR,
        })?;
        let mut head = Piece::cut(gallery, s.male, s.head, |color, key, dot| match (key, dot) {
            (KEY_EYE0 | KEY_MOUTH0, _) => FACE_DARK,
            (KEY_EYE1 | KEY_MOUTH1 | KEY_EYE_AND_MOUTH, _) => FACE_MID,
            (_, Some(Dot::Shoulder0 | Dot::Shoulder1)) => CLEAR,
            (_, Some(Dot::Eye0 | Dot::Eye1 | Dot::Nose | Dot::Mouth)) => FACE_MID,
            (KEY_SHOULDERS, _) => CLEAR,
            _ => color,
        })?;
        let mut eyes = Piece::cut(gallery, s.male, s.eyes, feature([KEY_EYE0, KEY_EYE1, KEY_EYE_AND_MOUTH], &[Dot::Eye0, Dot::Eye1]))?;
        let mut mouth =
            Piece::cut(gallery, s.male, s.nose_mouth, feature([KEY_MOUTH0, KEY_MOUTH1, KEY_EYE_AND_MOUTH], &[Dot::Nose, Dot::Mouth]))?;
        if s.flip {
            let between = |p: &Piece| (p.dot(Dot::Eye1).0 + p.dot(Dot::Eye0).0) * 0.5;
            shoulders.mirror(shoulders.dot(Dot::Chin).0);
            head.mirror(head.dot(Dot::Chin).0);
            eyes.mirror(between(&eyes));
            mouth.mirror(between(&mouth));
        }

        // The eyes onto the head, stretched sideways to its eyes' distance.
        let (from, to) = (eyes.dot(Dot::Eye0), head.dot(Dot::Eye0));
        let mut a = Affine::identity();
        a.translate(-from.0, -from.1)
            .scale(head.across(Dot::Eye0, Dot::Eye1) / eyes.across(Dot::Eye0, Dot::Eye1), 1.0)
            .translate(to.0, to.1);
        head.image.draw_affine(&eyes.image, &a);

        // Nose and mouth, stretched up and down half way to the head's own.
        let down = |p: &Piece| (p.dot(Dot::Nose).1 - p.dot(Dot::Mouth).1).abs();
        let ratio = down(&head) / down(&mouth);
        let (from, to) = (middle(mouth.dot(Dot::Nose), mouth.dot(Dot::Mouth)), middle(head.dot(Dot::Nose), head.dot(Dot::Mouth)));
        let mut a = Affine::identity();
        a.translate(-from.0, -from.1).scale(1.0, (1.0 - ratio) * 0.5 + ratio).translate(to.0, to.1);
        head.image.draw_affine(&mouth.image, &a);

        // Shoulders and head, each stretched half way to the other's width.
        let mut image = Picture::filled(PIECE.0, PIECE.1, CLEAR);
        let (hw, sw) = (head.across(Dot::Shoulder0, Dot::Shoulder1), shoulders.across(Dot::Shoulder0, Dot::Shoulder1));
        let half_way = |r: f64| (1.0 - r) * 0.5 + r;
        let m = middle(shoulders.dot(Dot::Shoulder0), shoulders.dot(Dot::Shoulder1));
        let mut on_shoulders = Affine::identity();
        on_shoulders.translate(-m.0, -m.1).scale(half_way(hw / sw), 1.0).translate(m.0, m.1);
        image.draw_affine(&shoulders.image, &on_shoulders);

        // The head's chin goes where the shoulders' chin dot came to lie.
        let (hc, sc) = (head.dot(Dot::Chin), shoulders.dot(Dot::Chin));
        let mut on_head = Affine::identity();
        on_head.translate(-hc.0, -hc.1).scale(WIDEST_HEAD.min(half_way(sw / hw)), 1.0).translate(sc.0, sc.1);
        let [s00, s01, s02, s10, s11, s12] = on_shoulders.m;
        let [h00, h01, h02, h10, h11, h12] = on_head.m;
        let dx = (sc.0 * s00 + sc.1 * s01 + s02) - (h01 * hc.1 + h00 * hc.0 + h02);
        let dy = (sc.0 * s10 + sc.1 * s11 + s12) - (h11 * hc.1 + h10 * hc.0 + h12);
        on_head.translate(dx, dy);
        image.draw_affine(&head.image, &on_head);

        // The height: from the first row with the head's colour, without
        // the hair.
        let hair = parse_int(lib.attr(s.male, s.head, "hairheight").unwrap_or(""));
        let mut height_in_pixels = 0;
        for y in 0..image.height {
            if (0..image.width).any(|x| image.texel(x, y)[..3] == FACE_DARK[..3]) {
                height_in_pixels = image.height as i64 - hair - y as i64;
            }
            if height_in_pixels != 0 {
                break;
            }
        }
        if s.palette != 0 {
            recolor(&mut image, gallery, s.palette as u32)?;
        }
        Ok(Face { image, height_in_pixels })
    }

    pub fn height_in_metres(&self) -> f64 {
        self.height_in_pixels as f64 * METRES_PER_PIXEL + LOWEST
    }
}

/// The five colours of the palette's first row (10 pixels apart) replaced by
/// those of a later one.
fn recolor(image: &mut Picture, gallery: &Gallery, palette: u32) -> Result<(), String> {
    let colors = &gallery.pictures[gallery.picture("FacePalette.png").ok_or("FacePalette.png is missing from the pack")?];
    let row = |y: u32| [0, 1, 2, 3, 4].map(|k| colors.texel(k * 10, y));
    let (old, new) = (row(0), row(palette * 10));
    for px in image.rgba.chunks_exact_mut(4) {
        if let Some(k) = old.iter().position(|c| c[..] == *px) {
            px.copy_from_slice(&new[k]);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_face_is_described_by_its_pieces() {
        let lib = FaceLib::parse(
            r#"<faces><sheet id="M0"><face age="40" bmi="20" canbeconfusing="head"/><face age="20" bmi="30" canbeconfusing="eyes mouth"/></sheet>
               <sheet id="F1"><face age="9"/></sheet></faces>"#,
        );
        let spec = FaceSpec { male: true, shoulders: 1, head: 0, eyes: 1, nose_mouth: 1, palette: 0, flip: false };
        assert_eq!(lib.meta(&spec), FaceMeta { age: 20.0 * 0.5 + 40.0 * 0.3 + 20.0 * 0.2, bmi: 22, confusing: true });
        assert!(!lib.meta(&FaceSpec { head: 1, ..spec }).confusing);
        assert_eq!(lib.attr(false, 4, "age"), Some("9"));
    }

    #[test]
    fn mirroring_swaps_about_a_line() {
        let mut image = Picture::filled(5, 1, CLEAR);
        for x in 0..5 {
            image.set(x, 0, [x as u8 + 1, 0, 0, 255]);
        }
        let mut p = Piece { image, dots: [(1.0, 0.0), (3.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0)] };
        p.mirror(1.4);
        let red: Vec<u8> = (0..5).map(|x| p.image.texel(x, 0)[0]).collect();
        assert_eq!(red, [3, 2, 1, 0, 0]);
        assert_eq!((p.dot(Dot::Eye0).0, p.dot(Dot::Eye1).0), (-1.0, 1.0));
    }
}
