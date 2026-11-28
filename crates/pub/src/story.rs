// Copyright (c) 2026 srt8hellcat2-ui. SPDX-License-Identifier: MIT OR Apache-2.0
//! Story formatting from a Quill text store, for callers that already know which story belongs in which
//! frame (the Publisher 97/98/2000 text recovery). It reads the same `Quill/QuillSub/CONTENTS` structure
//! that `quill.rs` decodes and builds a formatted text frame the way the 2002+ importer does, but takes
//! no part in the 2002+ import itself. Colours are not applied: the old files' colour tables are not
//! decoded.
use crate::{PubError, Result, quill};
use designcraft_doc::{Document, ItemId, LayerId, ParaFormat, SpreadRef};
use designcraft_geom::Rect;
use serde_json::json;

/// Decoded formatting for every story in one Quill stream.
pub struct StoryFormats {
    q: quill::Quill,
}

impl StoryFormats {
    /// Decode a `Quill/QuillSub/CONTENTS` stream.
    pub fn parse(stream: &[u8]) -> Result<Self> {
        Ok(Self { q: quill::parse(stream)? })
    }

    /// Whether the stream holds a story with this id.
    pub fn has_story(&self, id: u32) -> bool {
        self.q.stories.contains_key(&id)
    }

    /// Notes about formatting that could not be applied.
    pub fn warnings(&self) -> &[String] {
        &self.q.warnings
    }

    /// Add a text frame holding story `tid` at `rect`, with its character and paragraph formatting.
    pub fn add_frame(
        &self,
        doc: &mut Document,
        r: SpreadRef,
        layer: LayerId,
        rect: Rect,
        tid: u32,
        look: FrameLook,
    ) -> Result<(ItemId, Vec<String>)> {
        let q = &self.q;
        let mut warnings: Vec<String> = Vec::new();
        let Some(qs) = q.stories.get(&tid) else { return Err(PubError::Malformed("missing story".into())) };
        let units = symbol_mapped_units(q, qs);
        let (text, at, skipped, unit_count) = story_text(&units);
        if skipped {
            warnings.push("Fields and special characters (page numbers, dates) were left out of the text.".into());
        }
        let (id, sid) = doc.add_text_frame(r, rect, layer, &text, ParaFormat::default()).map_err(|e| PubError::Malformed(e.to_string()))?;
        if let Some(rgb) = look.fill {
            solid_fill(doc, id, rgb);
        }
        if let Some(weight) = look.border {
            solid_border(doc, id, weight);
        }
        let byte = |u: usize| at.get(u.min(at.len().saturating_sub(1))).copied().unwrap_or(0);
        let defaults = q.default_char.clone();
        let mut char_ops = Vec::new();
        let runs: Vec<(std::ops::Range<usize>, quill::CharStyle)> =
            if qs.chars.is_empty() { vec![(0..unit_count, defaults.clone())] } else { qs.chars.clone() };
        for (range, style) in runs {
            let (a, z) = (byte(range.start), byte(range.end));
            if z <= a {
                continue;
            }
            let mut ops: Vec<(&'static str, serde_json::Value)> = Vec::new();
            let font = style.font.or(defaults.font).and_then(|f| q.fonts.get(f as usize)).cloned();
            if let Some(f) = font.filter(|f| !f.is_empty()) {
                ops.push(("fontFamily", json!(f)));
            }
            let (bold, italic) = (style.bold.or(defaults.bold).unwrap_or(false), style.italic.or(defaults.italic).unwrap_or(false));
            let face = match (bold, italic) {
                (true, true) => "Bold Italic",
                (true, false) => "Bold",
                (false, true) => "Italic",
                _ => "Regular",
            };
            ops.push(("fontStyle", json!(face)));
            if let Some(s) = style.size_pt.or(defaults.size_pt).filter(|s| (0.1..=1296.0).contains(s)) {
                ops.push(("size", json!(s)));
            }
            if style.underline.or(defaults.underline).unwrap_or(false) {
                ops.push(("underline", json!(true)));
            }
            if let Some(rgb) = run_color(&style, &defaults, &look) {
                ops.push(("fill", json!(rgb_swatch(doc, rgb))));
            }
            if let Some(value) = style.capitalization.or(defaults.capitalization) {
                ops.push(("capitalization", json!(value)));
            }
            if let Some(value) = style.position.or(defaults.position) {
                ops.push(("position", json!(value)));
            }
            if let Some(value) = style.tracking.or(defaults.tracking).filter(|v| v.abs() <= 10_000.0) {
                ops.push(("tracking", json!(value)));
            }
            char_ops.push((a..z, ops));
        }
        let defaults_p = q.default_para.clone();
        let mut para_ops = Vec::new();
        let para_runs = if qs.paras.is_empty() { vec![(0..unit_count, defaults_p.clone())] } else { qs.paras.clone() };
        for (range, style) in &para_runs {
            let (a, z) = (byte(range.start), byte(range.end.saturating_sub(1)).max(byte(range.start)));
            let align = match style.align.or(defaults_p.align) {
                Some(1) => "right",
                Some(2) => "center",
                Some(6) => "leftJustified",
                _ => "left",
            };
            let mut ops: Vec<(&'static str, serde_json::Value)> = vec![("align", json!(align))];
            for (k, v) in [
                ("spaceBefore", style.space_before_pt.or(defaults_p.space_before_pt)),
                ("spaceAfter", style.space_after_pt.or(defaults_p.space_after_pt)),
                ("firstLineIndent", style.first_indent_pt.or(defaults_p.first_indent_pt)),
                ("leftIndent", style.left_indent_pt.or(defaults_p.left_indent_pt)),
                ("rightIndent", style.right_indent_pt.or(defaults_p.right_indent_pt)),
            ] {
                if let Some(v) = v.filter(|v| v.is_finite() && v.abs() < 10_000.0) {
                    ops.push((k, json!(v)));
                }
            }
            if let Some(bullet) = style.bullet.as_ref().or(defaults_p.bullet.as_ref()) {
                ops.push(("listType", json!("bullets")));
                if let Some(character) = bullet.character.or_else(|| defaults_p.bullet.as_ref().and_then(|b| b.character)) {
                    ops.push(("bulletChar", json!(character.to_string())));
                }
                if let Some(font) = bullet.font.or_else(|| defaults_p.bullet.as_ref().and_then(|b| b.font)).and_then(|f| q.fonts.get(f as usize)) {
                    ops.push(("bulletFont", json!(font)));
                }
            }
            let spacing = style.line_spacing.or(defaults_p.line_spacing);
            if let Some(quill::LineSpacing::Multiple(factor)) = spacing {
                ops.push(("autoLeading", json!(factor)));
            }
            para_ops.push((a..z, ops, spacing));
        }
        let mut failed = false;
        if let Some(st) = doc.story_mut(sid) {
            for (range, ops) in char_ops {
                st.format_chars(range, |cf| {
                    for (k, v) in &ops {
                        failed |= cf.over.set_json(k, v).is_err();
                    }
                });
            }
            for (range, ops, spacing) in para_ops {
                st.format_paras(range, |pf| {
                    if let Some(spacing) = spacing {
                        pf.chars.leading = Some(match spacing {
                            quill::LineSpacing::Exact(points) => designcraft_doc::Leading::Points(points),
                            quill::LineSpacing::Multiple(_) => designcraft_doc::Leading::Auto,
                        });
                    }
                    for (k, v) in &ops {
                        failed |= pf.para.set_json(k, v).is_err();
                    }
                });
            }
        }
        if failed {
            warnings.push("Some text formatting could not be applied.".into());
        }
        Ok((id, warnings))
    }
}

/// OBSERVATION (docs/pub-format/legacy-minimal-reader.md, "Text colour"): in the 97/98/2000 Quill stores a
/// character colour whose top byte is 0x90 carries a literal colour in its low three bytes as
/// 0x00BBGGRR (red in the lowest byte). Other tags (small palette numbers, 0x80 scheme/system values,
/// 0xe0e4 markers) are not decoded and leave the colour unset.
fn literal_rgb(v: u32) -> Option<[u8; 3]> {
    (v >> 24 == 0x90).then_some([(v & 0xff) as u8, ((v >> 8) & 0xff) as u8, ((v >> 16) & 0xff) as u8])
}

/// The name of the document swatch for this colour, adding it when it is not there yet.
fn rgb_swatch(doc: &mut Document, [r, g, b]: [u8; 3]) -> String {
    let name = format!("R={r} G={g} B={b}");
    if !doc.swatches.iter().any(|s| s.name == name) {
        let mut s = designcraft_color::Swatch::color(&name, designcraft_color::Color::rgb8(r, g, b));
        s.named = false;
        doc.swatches.push(s);
    }
    name
}

#[cfg(test)]
mod tests {
    use super::literal_rgb;

    #[test]
    fn a_0x90_colour_is_blue_green_red_in_the_low_three_bytes() {
        assert_eq!(literal_rgb(0x9099_6600), Some([0x00, 0x66, 0x99]));
        assert_eq!(literal_rgb(0x9033_6633), Some([0x33, 0x66, 0x33]));
    }

    #[test]
    fn other_tags_are_left_unset() {
        for v in [3, 0x8000_000c, 0xe0e4_0001, 0xffff_fffe, 0x0099_6600] {
            assert_eq!(literal_rgb(v), None);
        }
    }
}

/// How a frame looks beyond its text: a solid background, and the colour for text that sets none.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameLook {
    pub fill: Option<[u8; 3]>,
    pub text: Option<[u8; 3]>,
    /// The colours of the document colour scheme entries 1 to 5 (index 0 is unused), where they are known: a text
    /// colour of the form 0xE0E4_000N takes entry N.
    pub scheme: [Option<[u8; 3]>; 6],
    /// A black outline of this weight in points.
    pub border: Option<f64>,
}

/// Give an item a solid fill of this colour.
pub fn solid_fill(doc: &mut Document, id: ItemId, rgb: [u8; 3]) {
    let name = rgb_swatch(doc, rgb);
    if let Some(item) = doc.item_mut(id) {
        item.fill = designcraft_doc::Fill::swatch(&name);
    }
}

/// The colour of a run: its literal colour, else the colour the frame gives text that sets none or the
/// "automatic" colour (top half 0xe0e4).
fn run_color(style: &quill::CharStyle, defaults: &quill::CharStyle, look: &FrameLook) -> Option<[u8; 3]> {
    let fallback = look.text;
    match style.color.or(defaults.color) {
        // OBSERVATION (a Publisher 98 tri-fold with its PDF): the headings stored as 0xE0E4_0001 are drawn in the
        // colour of the scheme's first entry. Entries 1 to 5 are read; 6 and 7 are not.
        Some(v) if v >> 16 == 0xe0e4 && (1..=5).contains(&(v & 0xffff)) && look.scheme[(v & 0xffff) as usize].is_some() => {
            look.scheme[(v & 0xffff) as usize]
        }
        // A literal colour wins. The "automatic" reference (top half 0xe0e4) and the small palette numbers are not decoded;
        // on a frame that gives text a fallback colour (a dark fill, so light text) they take it.
        Some(v) => literal_rgb(v).or(fallback.filter(|_| v >> 16 == 0xe0e4 || v < 0x100)),
        None => fallback,
    }
}

/// A story's UTF-16 units as text (Publisher ends every paragraph with CR), each unit's byte offset in it (plus
/// the end), whether control characters (fields, page numbers) were left out, and the unit count without the
/// closing CR.
fn story_text(source: &[u16]) -> (String, Vec<usize>, bool, usize) {
    let mut text = String::new();
    let mut at = Vec::with_capacity(source.len() + 1);
    let mut units = source.to_vec();
    if units.last() == Some(&0x0d) {
        units.pop();
    }
    let mut skipped = false;
    for res in char::decode_utf16(units.iter().copied()) {
        let len16 = res.as_ref().map_or(1, |c| c.len_utf16());
        for _ in 0..len16 {
            at.push(text.len());
        }
        match res {
            Ok('\r') => text.push('\n'),
            Ok('\u{000b}') => text.push(designcraft_doc::FORCED_LINE_BREAK),
            Ok('\t') => text.push('\t'),
            // OBSERVATION (a Publisher 98 newsletter whose footers read "Page" and a number in the PDF Publisher
            // made): the page number is stored as a plain '#' after "Page ". A '#' anywhere else ("Order #:",
            // a column heading) is literal text in the donated files, so only this form becomes the field.
            Ok('#') if text.ends_with("Page ") => text.push(designcraft_doc::PAGE_NUMBER),
            Ok(c) if (c as u32) < 0x20 => skipped = true,
            Ok(c) => text.push(c),
            Err(_) => text.push(char::REPLACEMENT_CHARACTER),
        }
    }
    at.push(text.len());
    (text, at, skipped, units.len())
}

/// Give an item a solid black outline of this weight (points).
pub fn solid_border(doc: &mut Document, id: ItemId, weight: f64) {
    if let Some(item) = doc.item_mut(id) {
        item.stroke = designcraft_doc::Stroke { swatch: designcraft_color::swatch::BLACK.into(), weight, ..designcraft_doc::Stroke::default() };
    }
}

#[cfg(test)]
mod page_number_tests {
    use super::story_text;

    fn units(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn a_hash_after_page_is_the_page_number_and_other_hashes_stay_text() {
        let (page, ..) = story_text(&units("Page #\r"));
        assert_eq!(page, format!("Page {}", designcraft_doc::PAGE_NUMBER));
        let (order, ..) = story_text(&units("Order #: \r"));
        assert_eq!(order, "Order #: ");
        let (lone, ..) = story_text(&units("#\r"));
        assert_eq!(lone, "#");
    }
}

/// The Unicode character for a code of the "Symbol" font (the standard Symbol encoding): its Greek letters,
/// mathematical signs, arrows and the bullet. Codes the table does not cover return `None`.
fn symbol_unicode(code: u8) -> Option<u16> {
    const CAPS: [u16; 26] = [
        0x0391, 0x0392, 0x03A7, 0x0394, 0x0395, 0x03A6, 0x0393, 0x0397, 0x0399, 0x03D1, 0x039A, 0x039B, 0x039C, 0x039D, 0x039F, 0x03A0, 0x0398,
        0x03A1, 0x03A3, 0x03A4, 0x03A5, 0x03C2, 0x03A9, 0x039E, 0x03A8, 0x0396,
    ];
    const LOWER: [u16; 26] = [
        0x03B1, 0x03B2, 0x03C7, 0x03B4, 0x03B5, 0x03C6, 0x03B3, 0x03B7, 0x03B9, 0x03D5, 0x03BA, 0x03BB, 0x03BC, 0x03BD, 0x03BF, 0x03C0, 0x03B8,
        0x03C1, 0x03C3, 0x03C4, 0x03C5, 0x03D6, 0x03C9, 0x03BE, 0x03C8, 0x03B6,
    ];
    const HIGH: [u16; 64] = [
        0x20AC, 0x03D2, 0x2032, 0x2264, 0x2044, 0x221E, 0x0192, 0x2663, 0x2666, 0x2665, 0x2660, 0x2194, 0x2190, 0x2191, 0x2192, 0x2193, // A0
        0x00B0, 0x00B1, 0x2033, 0x2265, 0x00D7, 0x221D, 0x2202, 0x2022, 0x00F7, 0x2260, 0x2261, 0x2248, 0x2026, 0, 0, 0x21B5, // B0
        0x2135, 0x2111, 0x211C, 0x2118, 0x2297, 0x2295, 0x2205, 0x2229, 0x222A, 0x2283, 0x2287, 0x2284, 0x2282, 0x2286, 0x2208, 0x2209, // C0
        0x2220, 0x2207, 0x00AE, 0x00A9, 0x2122, 0x220F, 0x221A, 0x22C5, 0x00AC, 0x2227, 0x2228, 0x21D4, 0x21D0, 0x21D1, 0x21D2, 0x21D3, // D0
    ];
    let mapped = match code {
        0x20..=0x7E => match code {
            0x22 => 0x2200,
            0x24 => 0x2203,
            0x27 => 0x220B,
            0x2A => 0x2217,
            0x2D => 0x2212,
            0x40 => 0x2245,
            0x41..=0x5A => CAPS[usize::from(code - 0x41)],
            0x5C => 0x2234,
            0x5E => 0x22A5,
            0x61..=0x7A => LOWER[usize::from(code - 0x61)],
            0x7E => 0x223C,
            other => u16::from(other),
        },
        0xA0..=0xDF => HIGH[usize::from(code - 0xA0)],
        0xE0 => 0x25CA,
        0xE5 => 0x2211,
        0xF2 => 0x222B,
        _ => 0,
    };
    (mapped != 0).then_some(mapped)
}

#[cfg(test)]
mod symbol_tests {
    use super::symbol_unicode;

    #[test]
    fn symbol_codes_become_greek_math_and_the_bullet() {
        assert_eq!(symbol_unicode(b'a'), Some(0x03B1));
        assert_eq!(symbol_unicode(b'W'), Some(0x03A9));
        assert_eq!(symbol_unicode(0xA3), Some(0x2264));
        assert_eq!(symbol_unicode(0xB7), Some(0x2022));
        assert_eq!(symbol_unicode(b'5'), Some(u16::from(b'5')));
        assert_eq!(symbol_unicode(0xBD), None);
    }
}

/// The story's units with the characters of runs in the "Symbol" font replaced by their Unicode characters.
///
/// OBSERVATION (donated files): characters of the "Symbol" font are stored as the private-use code points
/// U+F020 to U+F0FF (the code in the low byte). Inside a run whose font is Symbol they become the character of
/// the standard Symbol encoding, so a bullet or a Greek letter shows instead of a box.
fn symbol_mapped_units(q: &quill::Quill, qs: &quill::QStory) -> Vec<u16> {
    let mut units = qs.units.clone();
    for (range, style) in &qs.chars {
        let font = style.font.or(q.default_char.font).and_then(|f| q.fonts.get(f as usize));
        if !font.is_some_and(|f| f.eq_ignore_ascii_case("Symbol")) {
            continue;
        }
        for u in units.get_mut(range.clone()).unwrap_or_default() {
            if let Some(c) = Some(*u).filter(|u| (0xF020..=0xF0FF).contains(u)).and_then(|u| symbol_unicode((u & 0xff) as u8)) {
                *u = c;
            }
        }
    }
    units
}

#[cfg(test)]
mod scheme_text_tests {
    use super::*;

    fn style(color: u32) -> quill::CharStyle {
        quill::CharStyle { color: Some(color), ..Default::default() }
    }

    #[test]
    fn a_scheme_entry_text_colour_takes_the_entry_and_unknown_entries_keep_the_frame_colour() {
        let mut look = FrameLook { text: Some([9, 9, 9]), ..Default::default() };
        look.scheme[1] = Some([204, 0, 51]);
        let none = quill::CharStyle::default();
        assert_eq!(run_color(&style(0xe0e4_0001), &none, &look), Some([204, 0, 51]));
        // Entry 2 is not known, entry 7 is not read: the frame's own text colour is used.
        assert_eq!(run_color(&style(0xe0e4_0002), &none, &look), Some([9, 9, 9]));
        assert_eq!(run_color(&style(0xe0e4_0007), &none, &look), Some([9, 9, 9]));
        // A literal colour still wins.
        assert_eq!(run_color(&style(0x9099_6600), &none, &look), Some([0x00, 0x66, 0x99]));
    }
}
