//! Find the LCD panel, crop it, and undo mild perspective.

pub(super) fn crops(gray: &[u8], width: u32, height: u32) -> Vec<(Vec<u8>, u32, u32)> {
    let mut out = vec![(gray.to_vec(), width, height)];
    if let Some((x0, y0, x1, y1)) = lcd_box(gray, width, height) {
        let cropped = crop(gray, width, x0, y0, x1, y1);
        if cropped.1 >= 48 && cropped.2 >= 48 && (cropped.1 < width || cropped.2 < height) {
            if let Some(flat) = flatten_perspective(&cropped.0, cropped.1, cropped.2) {
                out.push(flat);
            }
            out.push(cropped);
        }
    }
    out
}

pub(super) fn rotate90(gray: &[u8], width: u32, height: u32) -> (Vec<u8>, u32, u32) {
    let mut out = vec![0u8; gray.len()];
    for y in 0..height {
        for x in 0..width {
            let nx = height - 1 - y;
            let ny = x;
            out[(ny * height + nx) as usize] = gray[(y * width + x) as usize];
        }
    }
    (out, height, width)
}

fn lcd_box(gray: &[u8], width: u32, height: u32) -> Option<(u32, u32, u32, u32)> {
    let mut row = vec![0u32; height as usize];
    let mut col = vec![0u32; width as usize];
    for y in 0..height {
        for x in 0..width {
            let value = gray[(y * width + x) as usize];
            if (70..=235).contains(&value) {
                row[y as usize] += 1;
                col[x as usize] += 1;
            }
        }
    }
    let row_min = (width / 5).max(8);
    let col_min = (height / 5).max(8);
    let (y0, y1) = longest_run(&row, row_min)?;
    let (x0, x1) = longest_run(&col, col_min)?;
    if (x1 - x0) < 40 || (y1 - y0) < 40 {
        return None;
    }
    let pad_x = ((x1 - x0) / 18).max(2);
    let pad_y = ((y1 - y0) / 18).max(2);
    Some((
        x0.saturating_sub(pad_x),
        y0.saturating_sub(pad_y),
        (x1 + pad_x).min(width - 1),
        (y1 + pad_y).min(height - 1),
    ))
}

fn longest_run(values: &[u32], min: u32) -> Option<(u32, u32)> {
    let mut best = None;
    let mut start = None;
    for (index, value) in values.iter().enumerate() {
        if *value >= min {
            if start.is_none() {
                start = Some(index as u32);
            }
        } else if let Some(from) = start.take() {
            let run = (from, index as u32 - 1);
            if best.is_none_or(|(a, b)| run.1 - run.0 > b - a) {
                best = Some(run);
            }
        }
    }
    if let Some(from) = start {
        let run = (from, values.len() as u32 - 1);
        if best.is_none_or(|(a, b)| run.1 - run.0 > b - a) {
            best = Some(run);
        }
    }
    best
}

fn crop(gray: &[u8], width: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> (Vec<u8>, u32, u32) {
    let out_w = x1 - x0 + 1;
    let out_h = y1 - y0 + 1;
    let mut out = vec![0u8; (out_w * out_h) as usize];
    for y in 0..out_h {
        let src = ((y0 + y) * width + x0) as usize;
        let dst = (y * out_w) as usize;
        out[dst..dst + out_w as usize].copy_from_slice(&gray[src..src + out_w as usize]);
    }
    (out, out_w, out_h)
}

fn flatten_perspective(gray: &[u8], width: u32, height: u32) -> Option<(Vec<u8>, u32, u32)> {
    let top = edge_span(gray, width, height, true)?;
    let bottom = edge_span(gray, width, height, false)?;
    let top_w = top.1.saturating_sub(top.0);
    let bot_w = bottom.1.saturating_sub(bottom.0);
    if top_w < 24 || bot_w < 24 {
        return None;
    }
    let skew = top_w.abs_diff(bot_w);
    if skew * 8 < top_w.max(bot_w) {
        return None;
    }
    let mut out = vec![0u8; gray.len()];
    for y in 0..height {
        let t = y as f32 / (height.saturating_sub(1).max(1) as f32);
        let left = top.0 as f32 + (bottom.0 as f32 - top.0 as f32) * t;
        let right = top.1 as f32 + (bottom.1 as f32 - top.1 as f32) * t;
        let span = (right - left).max(1.0);
        for x in 0..width {
            let src_x = left + (x as f32 / (width.saturating_sub(1).max(1) as f32)) * span;
            out[(y * width + x) as usize] = sample(gray, width, height, src_x, y as f32);
        }
    }
    Some((out, width, height))
}

fn edge_span(gray: &[u8], width: u32, height: u32, top: bool) -> Option<(u32, u32)> {
    let band = (height / 12).max(2);
    let y0 = if top { 0 } else { height.saturating_sub(band) };
    let y1 = if top { band.min(height) } else { height };
    let mut left = width;
    let mut right = 0;
    for y in y0..y1 {
        for x in 0..width {
            let value = gray[(y * width + x) as usize];
            if (70..=235).contains(&value) {
                left = left.min(x);
                right = right.max(x);
            }
        }
    }
    if right > left {
        Some((left, right))
    } else {
        None
    }
}

fn sample(gray: &[u8], width: u32, height: u32, x: f32, y: f32) -> u8 {
    let x = x.clamp(0.0, width.saturating_sub(1) as f32);
    let y = y.clamp(0.0, height.saturating_sub(1) as f32);
    gray[(y.round() as u32 * width + x.round() as u32) as usize]
}
