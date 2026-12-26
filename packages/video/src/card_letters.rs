use ab_glyph::{Font, FontRef, GlyphId, PxScale};
use rustybuzz::{Face, UnicodeBuffer};

const BOLD: &[u8] = include_bytes!("../fonts/inter-bold.otf");
const SEMIBOLD: &[u8] = include_bytes!("../fonts/inter-semibold.otf");
const MISSING: u32 = 0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weight {
    Bold,
    Semibold,
}

pub struct Letters {
    face: Face<'static>,
    font: FontRef<'static>,
    tracking: f32,
}

#[derive(Debug, Clone, Copy)]
struct Letter {
    id: u32,
    left: f32,
    top: f32,
}

impl Letters {
    pub fn load(weight: Weight) -> Option<Self> {
        let (bytes, tracking) = match weight {
            Weight::Bold => (BOLD, -0.02),
            Weight::Semibold => (SEMIBOLD, 0.0),
        };
        Some(Self {
            face: Face::from_slice(bytes, 0)?,
            font: FontRef::try_from_slice(bytes).ok()?,
            tracking,
        })
    }

    fn build_line(&self, text: &str) -> (Vec<Letter>, f32) {
        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(text);
        let shaped = rustybuzz::shape(&self.face, &[], buffer);
        let units = get_units(self.face.units_per_em());
        let mut letters = Vec::new();
        let mut left = 0.0;
        for (info, place) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
            letters.push(Letter {
                id: info.glyph_id,
                left: left + get_units(place.x_offset) / units,
                top: -get_units(place.y_offset) / units,
            });
            left += get_units(place.x_advance) / units + self.tracking;
        }
        (letters, left.max(0.0))
    }

    pub fn measure_line(&self, text: &str) -> f32 {
        self.build_line(text).1
    }

    pub fn has_letters(&self, text: &str) -> bool {
        let words = text.split_whitespace();
        let mut lines = words.map(|word| self.build_line(word).0);
        lines.all(|line| line.iter().all(|letter| letter.id != MISSING))
    }

    pub fn render_line(
        &self,
        text: &str,
        (size, left, base): (f32, f32, f32),
        mut paint: impl FnMut((i32, i32), f32),
    ) {
        let units = self.font.units_per_em().unwrap_or(1.0);
        let scale = PxScale::from(size * self.font.height_unscaled() / units);
        for letter in self.build_line(text).0 {
            let id = GlyphId(u16::try_from(letter.id).unwrap_or_default());
            let place = (left + letter.left * size, base + letter.top * size);
            let glyph = id.with_scale_and_position(scale, place);
            let Some(shape) = self.font.outline_glyph(glyph) else {
                continue;
            };
            let bounds = shape.px_bounds();
            let (across, down) = (get_pixel(bounds.min.x), get_pixel(bounds.min.y));
            shape.draw(|x, y, share| {
                let place = (across + x.cast_signed(), down + y.cast_signed());
                paint(place, share.clamp(0.0, 1.0));
            });
        }
    }
}

#[allow(clippy::cast_precision_loss)]
fn get_units(units: i32) -> f32 {
    units as f32
}

#[allow(clippy::cast_possible_truncation)]
fn get_pixel(place: f32) -> i32 {
    place.floor() as i32
}
