use std::collections::BTreeMap;

use pdf_writer::types::{CidFontType, FontFlags, SystemInfo, UnicodeCmap};
use pdf_writer::{Content, Finish, Name, Pdf, Rect, Ref, Str};
use ttf_parser::{Face, GlyphId};

use crate::i18n::Dict;
use crate::model::{Average, Reading, average};

const FONT_BYTES: &[u8] = include_bytes!("../assets/IBMPlexSans-Regular.ttf");
const PAGE_WIDTH: f32 = 595.0;
const PAGE_HEIGHT: f32 = 842.0;
const MARGIN: f32 = 40.0;

pub fn render(
    dict: Dict,
    name: &str,
    start: &str,
    end: &str,
    readings: &[Reading],
    alert: Option<&str>,
) -> Vec<u8> {
    let face = Face::parse(FONT_BYTES, 0).expect("embedded font");
    let summary = average(readings);
    let pages = layout(&face, dict, name, start, end, readings, summary, alert);
    let mut used = BTreeMap::new();
    let streams: Vec<Vec<u8>> = pages
        .iter()
        .map(|page| content_stream(&face, page, &mut used))
        .collect();
    write_pdf(&face, &streams, &used)
}

struct Draw {
    x: f32,
    y: f32,
    size: f32,
    text: String,
}

#[allow(clippy::too_many_arguments)]
fn layout(
    face: &Face<'_>,
    dict: Dict,
    name: &str,
    start: &str,
    end: &str,
    readings: &[Reading],
    summary: Option<Average>,
    alert: Option<&str>,
) -> Vec<Vec<Draw>> {
    let mut pages = vec![Vec::new()];
    let mut y = PAGE_HEIGHT - MARGIN;

    let line = |pages: &mut Vec<Vec<Draw>>, y: &mut f32, size: f32, gap: f32, text: String| {
        if *y < MARGIN + 24.0 {
            pages.push(Vec::new());
            *y = PAGE_HEIGHT - MARGIN;
        }
        pages.last_mut().unwrap().push(Draw {
            x: MARGIN,
            y: *y,
            size,
            text,
        });
        *y -= gap;
    };

    line(&mut pages, &mut y, 16.0, 22.0, dict.pdf_title.to_string());
    if !name.trim().is_empty() {
        line(&mut pages, &mut y, 11.0, 16.0, name.trim().to_string());
    }
    line(
        &mut pages,
        &mut y,
        11.0,
        16.0,
        format!("{} – {}", dict.format_date(start), dict.format_date(end)),
    );
    line(&mut pages, &mut y, 9.0, 16.0, dict.disclaimer.to_string());
    if let Some(alert) = alert {
        line(&mut pages, &mut y, 10.0, 16.0, alert.to_string());
    }
    if let Some(summary) = summary {
        let pulse = summary
            .pulse
            .map(|pulse| pulse.to_string())
            .unwrap_or_else(|| "–".into());
        line(
            &mut pages,
            &mut y,
            11.0,
            16.0,
            format!(
                "{} {}/{} · {} {} · {} {}",
                dict.pdf_average,
                summary.systolic,
                summary.diastolic,
                dict.pulse,
                pulse,
                dict.pdf_count,
                summary.count
            ),
        );
    } else {
        line(&mut pages, &mut y, 11.0, 16.0, dict.pdf_none.to_string());
    }
    y -= 6.0;

    let mut rows: Vec<Reading> = readings.to_vec();
    rows.sort_by(|left, right| {
        left.date
            .cmp(&right.date)
            .then(left.slot.index().cmp(&right.slot.index()))
    });

    let mut header = true;
    for reading in rows {
        if y < MARGIN + 28.0 {
            pages.push(Vec::new());
            y = PAGE_HEIGHT - MARGIN;
            header = true;
        }
        if header {
            push_row(
                pages.last_mut().unwrap(),
                y,
                8.0,
                dict.date,
                dict.slot,
                dict.time,
                dict.systolic,
                dict.diastolic,
                dict.pulse,
                dict.note,
            );
            y -= 14.0;
            header = false;
        }
        let note = fit(face, &reading.note, 8.0, 200.0);
        push_row(
            pages.last_mut().unwrap(),
            y,
            8.0,
            &dict.format_date(&reading.date),
            dict.slot(reading.slot),
            &reading.time,
            &reading.systolic.to_string(),
            &reading.diastolic.to_string(),
            &reading
                .pulse
                .map(|pulse| pulse.to_string())
                .unwrap_or_default(),
            &note,
        );
        y -= 13.0;
    }

    for (index, page) in pages.iter_mut().enumerate() {
        page.push(Draw {
            x: MARGIN,
            y: 28.0,
            size: 8.0,
            text: format!("{} {}", dict.page, index + 1),
        });
    }
    pages
}

#[allow(clippy::too_many_arguments)]
fn push_row(
    page: &mut Vec<Draw>,
    y: f32,
    size: f32,
    date: &str,
    slot: &str,
    time: &str,
    systolic: &str,
    diastolic: &str,
    pulse: &str,
    note: &str,
) {
    let columns = [
        (MARGIN, date),
        (112.0, slot),
        (190.0, time),
        (236.0, systolic),
        (278.0, diastolic),
        (320.0, pulse),
        (362.0, note),
    ];
    for (x, text) in columns {
        page.push(Draw {
            x,
            y,
            size,
            text: text.to_string(),
        });
    }
}

fn content_stream(face: &Face<'_>, page: &[Draw], used: &mut BTreeMap<u16, char>) -> Vec<u8> {
    let mut content = Content::new();
    for draw in page {
        let glyphs = encode(face, &draw.text, used);
        if glyphs.is_empty() {
            continue;
        }
        content.begin_text();
        content.set_font(Name(b"F1"), draw.size);
        content.set_text_matrix([1.0, 0.0, 0.0, 1.0, draw.x, draw.y]);
        content.show(Str(&glyphs));
        content.end_text();
    }
    content.finish().as_slice().to_vec()
}

fn encode(face: &Face<'_>, text: &str, used: &mut BTreeMap<u16, char>) -> Vec<u8> {
    let mut bytes = Vec::new();
    for ch in text.chars() {
        let Some(glyph) = face.glyph_index(ch) else {
            continue;
        };
        if glyph.0 == 0 {
            continue;
        }
        used.entry(glyph.0).or_insert(ch);
        bytes.extend(glyph.0.to_be_bytes());
    }
    bytes
}

fn fit(face: &Face<'_>, text: &str, size: f32, max_width: f32) -> String {
    let text = text.trim();
    if text_width(face, text, size) <= max_width {
        return text.to_string();
    }
    let mut kept: String = text.chars().take(48).collect();
    while !kept.is_empty() && text_width(face, &format!("{kept}…"), size) > max_width {
        kept.pop();
    }
    format!("{kept}…")
}

fn text_width(face: &Face<'_>, text: &str, size: f32) -> f32 {
    let scale = size / f32::from(face.units_per_em());
    text.chars()
        .map(|ch| {
            face.glyph_index(ch)
                .and_then(|glyph| face.glyph_hor_advance(glyph))
                .unwrap_or(0)
        })
        .map(f32::from)
        .sum::<f32>()
        * scale
}

fn write_pdf(face: &Face<'_>, streams: &[Vec<u8>], used: &BTreeMap<u16, char>) -> Vec<u8> {
    let mut pdf = Pdf::new();
    let catalog_id = Ref::new(1);
    let pages_id = Ref::new(2);
    let font_file_id = Ref::new(3);
    let descriptor_id = Ref::new(4);
    let cid_id = Ref::new(5);
    let type0_id = Ref::new(6);
    let unicode_id = Ref::new(7);
    let mut next = 8;

    let mut page_ids = Vec::new();
    let mut content_ids = Vec::new();
    for _ in streams {
        page_ids.push(Ref::new(next));
        next += 1;
        content_ids.push(Ref::new(next));
        next += 1;
    }

    pdf.catalog(catalog_id).pages(pages_id);
    pdf.pages(pages_id)
        .kids(page_ids.iter().copied())
        .count(page_ids.len() as i32);

    for (page_id, content_id) in page_ids.iter().zip(&content_ids) {
        let mut page = pdf.page(*page_id);
        page.media_box(Rect::new(0.0, 0.0, PAGE_WIDTH, PAGE_HEIGHT));
        page.parent(pages_id);
        page.contents(*content_id);
        page.resources().fonts().pair(Name(b"F1"), type0_id);
        page.finish();
    }
    for (content_id, stream) in content_ids.iter().zip(streams) {
        pdf.stream(*content_id, stream);
    }

    let scale = 1000.0 / f32::from(face.units_per_em());
    let bbox = face.global_bounding_box();
    pdf.font_descriptor(descriptor_id)
        .name(Name(b"IBMPlexSans-Regular"))
        .flags(FontFlags::NON_SYMBOLIC)
        .bbox(Rect::new(
            f32::from(bbox.x_min) * scale,
            f32::from(bbox.y_min) * scale,
            f32::from(bbox.x_max) * scale,
            f32::from(bbox.y_max) * scale,
        ))
        .italic_angle(0.0)
        .ascent(f32::from(face.ascender()) * scale)
        .descent(f32::from(face.descender()) * scale)
        .cap_height(f32::from(face.capital_height().unwrap_or(face.ascender())) * scale)
        .stem_v(80.0)
        .font_file2(font_file_id);

    let info = SystemInfo {
        registry: Str(b"Adobe"),
        ordering: Str(b"Identity"),
        supplement: 0,
    };
    let mut cid = pdf.cid_font(cid_id);
    cid.subtype(CidFontType::Type2)
        .base_font(Name(b"IBMPlexSans-Regular"))
        .system_info(info)
        .font_descriptor(descriptor_id)
        .default_width(500.0)
        .cid_to_gid_map_predefined(Name(b"Identity"));
    if !used.is_empty() {
        let mut widths = cid.widths();
        for &glyph in used.keys() {
            let advance = face.glyph_hor_advance(GlyphId(glyph)).unwrap_or(500);
            widths.consecutive(glyph, [f32::from(advance) * scale]);
        }
    }
    cid.finish();

    pdf.type0_font(type0_id)
        .base_font(Name(b"IBMPlexSans-Regular"))
        .encoding_predefined(Name(b"Identity-H"))
        .descendant_font(cid_id)
        .to_unicode(unicode_id);

    let mut cmap = UnicodeCmap::new(Name(b"BpUnicode"), info);
    for (&glyph, &ch) in used {
        cmap.pair(glyph, ch);
    }
    let cmap_bytes = cmap.finish();
    pdf.stream(unicode_id, cmap_bytes.as_slice());
    pdf.stream(font_file_id, FONT_BYTES);
    pdf.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::{Dict, Locale};
    use crate::model::Slot;

    #[test]
    fn russian_pdf_embeds_the_font_and_maps_cyrillic() {
        let reading = Reading {
            date: "2026-12-13".into(),
            slot: Slot::Morning,
            systolic: 128,
            diastolic: 82,
            pulse: Some(74),
            time: "08:15".into(),
            note: "кофе".into(),
        };
        let bytes = render(
            Dict::get(Locale::Ru),
            "Анна",
            "2026-12-07",
            "2026-12-13",
            &[reading],
            None,
        );
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("%PDF"));
        assert!(text.contains("IBMPlexSans-Regular"));
        assert!(text.contains("043A"));
        assert!(bytes.windows(8).any(|window| window == &FONT_BYTES[..8]));
    }
}
