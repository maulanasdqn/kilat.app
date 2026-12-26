use serde::{Deserialize, Serialize};

use super::file_brand::parse_color;

const DARK: (&str, [u8; 3]) = ("Dark", [20, 20, 20]);
const LIGHT: (&str, [u8; 3]) = ("Light", [245, 239, 228]);
const MOST_BRAND_COLORS: usize = 2;
const NEAR: u32 = 60;
const GRAY_SPREAD: u8 = 24;
const PALE: u8 = 110;
const DEEP: u8 = 160;
const MIDDLE: u32 = 330;
const HUES: [(u32, &str); 9] = [
    (15, "Red"),
    (36, "Orange"),
    (68, "Yellow"),
    (172, "Green"),
    (200, "Teal"),
    (255, "Blue"),
    (290, "Purple"),
    (345, "Pink"),
    (360, "Red"),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct CardColor {
    pub name: String,
    pub color: String,
}

fn format_color([red, green, blue]: [u8; 3]) -> String {
    format!("#{red:02X}{green:02X}{blue:02X}")
}

fn measure_distance(one: [u8; 3], other: [u8; 3]) -> u32 {
    let parts = one.iter().zip(other);
    parts
        .map(|(part, other)| u32::from(part.abs_diff(other)))
        .sum()
}

fn find_hue([red, green, blue]: [u8; 3]) -> u32 {
    let [red, green, blue] = [red, green, blue].map(i32::from);
    let most = red.max(green).max(blue);
    let spread = (most - red.min(green).min(blue)).max(1);
    let hue = if most == red {
        60 * (green - blue) / spread
    } else if most == green {
        120 + 60 * (blue - red) / spread
    } else {
        240 + 60 * (red - green) / spread
    };
    hue.rem_euclid(360).unsigned_abs()
}

fn find_color_name(color: [u8; 3]) -> &'static str {
    let (most, least) = color.iter().fold((0, u8::MAX), |(most, least), part| {
        (most.max(*part), least.min(*part))
    });
    if most - least < GRAY_SPREAD {
        return "Gray";
    }
    let hue = find_hue(color);
    let mut hues = HUES.iter();
    let name = hues.find(|(end, _)| hue < *end);
    match name.map_or("Red", |(_, name)| name) {
        "Red" if least > PALE => "Pink",
        "Orange" if most < DEEP => "Brown",
        name => name,
    }
}

fn build_color(name: &str, color: [u8; 3]) -> CardColor {
    CardColor {
        name: name.to_string(),
        color: format_color(color),
    }
}

fn list_brand_colors(colors: &[String]) -> Vec<[u8; 3]> {
    let mut found: Vec<[u8; 3]> = Vec::new();
    for color in colors.iter().filter_map(|color| parse_color(color)) {
        let is_known = |other: &[u8; 3]| measure_distance(color, *other) < NEAR;
        if ![DARK.1, LIGHT.1, [255; 3]]
            .iter()
            .chain(&found)
            .any(is_known)
        {
            found.push(color);
        }
    }
    found.truncate(MOST_BRAND_COLORS);
    found
}

fn build_names(colors: &[[u8; 3]]) -> Vec<String> {
    let names: Vec<&str> = colors.iter().map(|color| find_color_name(*color)).collect();
    let [one, other] = names.as_slice() else {
        return names.into_iter().map(str::to_string).collect();
    };
    if one != other {
        return vec![(*one).to_string(), (*other).to_string()];
    }
    let light = |color: &[u8; 3]| color.iter().map(|part| u32::from(*part)).sum::<u32>();
    let sums: Vec<u32> = colors.iter().map(light).collect();
    let is_first_dark = sums.first() < sums.last();
    let words = if is_first_dark {
        ["Dark", "Light"]
    } else {
        ["Light", "Dark"]
    };
    let name = one.to_lowercase();
    words.iter().map(|word| format!("{word} {name}")).collect()
}

pub fn list_card_colors(brand_colors: &[String]) -> Vec<CardColor> {
    let found = list_brand_colors(brand_colors);
    let names = build_names(&found);
    let mut colors: Vec<CardColor> = names
        .iter()
        .zip(&found)
        .map(|(name, color)| build_color(name, *color))
        .collect();
    let is_light =
        |color: &[u8; 3]| color.iter().map(|part| u32::from(*part)).sum::<u32>() > MIDDLE;
    let has_light = !found.is_empty() && found.iter().all(is_light);
    if found.is_empty() || has_light {
        colors.push(build_color(DARK.0, DARK.1));
    }
    if !has_light || found.len() < MOST_BRAND_COLORS {
        colors.push(build_color(LIGHT.0, LIGHT.1));
    }
    colors
}

#[cfg(test)]
#[path = "card_color_tests.rs"]
mod tests;
