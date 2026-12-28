//! The embedded fonts and the type roles of the interface.
//!
//! `tools/build_fonts.py` makes the font files.

use bevy::prelude::*;

const SLOGAN: Handle<Font> = Handle::weak_from_u128(0x6f1c_52d0_9b7e_4a31_8d25_1984_0000_0001);
const SLAB: Handle<Font> = Handle::weak_from_u128(0x6f1c_52d0_9b7e_4a31_8d25_1984_0000_0002);

/// Small text stays readable when a compact window reduces the interface to 75%.
pub const SMALL: f32 = 16.0;
pub const BODY: f32 = 18.0;

pub fn install(app: &mut App) {
    // Headless apps have no text plugin.
    app.init_resource::<Assets<Font>>();
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    for (handle, bytes) in [
        // Text without a font handle uses the default handle.
        (
            Handle::default(),
            include_bytes!("fonts/DoomResort-Text.ttf").as_slice(),
        ),
        (
            SLOGAN,
            include_bytes!("fonts/DoomResort-Slogan.ttf").as_slice(),
        ),
        (SLAB, include_bytes!("fonts/DoomResort-Slab.ttf").as_slice()),
    ] {
        let font = Font::try_from_bytes(bytes.to_vec()).expect("the embedded fonts are valid");
        fonts.insert(&handle, font);
    }
}

/// Labels, table rows, and sentences.
pub fn text(size: f32) -> TextFont {
    TextFont {
        font_size: size,
        ..default()
    }
}

/// Titles, buttons, and the numbers that the player reads at speed.
pub fn slogan(size: f32) -> TextFont {
    TextFont {
        font: SLOGAN,
        ..text(size)
    }
}

/// The one official word on a notice, form, or stamp.
pub fn slab(size: f32) -> TextFont {
    TextFont {
        font: SLAB,
        ..text(size)
    }
}

/// All embedded fonts have these glyphs. They include the Romanian comma-below letters.
pub fn has_glyph(c: char) -> bool {
    matches!(c, ' '..='~' | '\u{a0}'..='\u{148}' | '\u{14a}'..='\u{17e}' | 'Ș'..='ț')
        || "–—‘’“”„…".contains(c)
}

/// Keep the characters that the fonts can show. Limit the length in characters.
pub fn fit_label(name: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    let filtered: String = name.chars().filter(|&c| has_glyph(c)).collect();
    let label = filtered.trim();
    if label.chars().count() > max {
        let start: String = label.chars().take(max - 1).collect();
        format!("{}…", start.trim_end())
    } else {
        label.to_owned()
    }
}

#[cfg(test)]
#[test]
fn fit_label_strips_unsupported_glyphs_trims_edges_and_respects_zero_limit() {
    assert_eq!(fit_label("anything", 0), "");
    assert_eq!(fit_label("™ NVIDIA GeForce ", 40), "NVIDIA GeForce");
    assert_eq!(fit_label("A", 1), "A");
    assert_eq!(fit_label("AB", 1), "…");
}
