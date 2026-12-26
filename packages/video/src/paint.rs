use kilat_core::domain::file_brand::parse_color;

const FULL: f64 = 255.0;
const RED_SHARE: f64 = 0.2126;
const GREEN_SHARE: f64 = 0.7152;
const BLUE_SHARE: f64 = 0.0722;
const GLOW: f64 = 0.05;
const PLAIN_SPREAD: u8 = 24;
const GOOD_CONTRAST: f64 = 4.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Paint(pub [u8; 3]);

fn read_light(value: u8) -> f64 {
    let share = f64::from(value) / FULL;
    if share <= 0.040_45 {
        share / 12.92
    } else {
        ((share + 0.055) / 1.055).powf(2.4)
    }
}

impl Paint {
    pub const WHITE: Self = Self([255; 3]);
    pub const BLACK: Self = Self([0; 3]);
    pub const DARK: Self = Self([20; 3]);

    fn read_lightness(self) -> f64 {
        let [red, green, blue] = self.0.map(read_light);
        red * RED_SHARE + green * GREEN_SHARE + blue * BLUE_SHARE
    }

    pub fn find_contrast(self, other: Self) -> f64 {
        let (own, other) = (self.read_lightness(), other.read_lightness());
        (own.max(other) + GLOW) / (own.min(other) + GLOW)
    }

    #[must_use]
    pub fn find_words_paint(self) -> Self {
        if self.find_contrast(Self::WHITE) >= GOOD_CONTRAST {
            Self::WHITE
        } else {
            Self::BLACK
        }
    }

    pub fn is_plain(self) -> bool {
        let [red, green, blue] = self.0;
        red.max(green).max(blue) - red.min(green).min(blue) < PLAIN_SPREAD
    }

    pub fn parse(color: &str) -> Option<Self> {
        parse_color(color).map(Self)
    }

    pub fn format_css(self) -> String {
        let [red, green, blue] = self.0;
        format!("#{red:02X}{green:02X}{blue:02X}")
    }

    pub fn format_filter(self) -> String {
        let [red, green, blue] = self.0;
        format!("0x{red:02X}{green:02X}{blue:02X}")
    }

    pub fn format_subtitle(self) -> String {
        let [red, green, blue] = self.0;
        format!("&H{blue:02X}{green:02X}{red:02X}&")
    }
}

#[cfg(test)]
#[path = "paint_tests.rs"]
mod tests;
