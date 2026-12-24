use super::prep::{components, dilate};

#[derive(Clone, Copy)]
pub(super) struct Blob {
    pub min_x: u32,
    pub min_y: u32,
    pub max_x: u32,
    pub max_y: u32,
}

impl Blob {
    fn width(self) -> u32 {
        self.max_x - self.min_x + 1
    }
    fn height(self) -> u32 {
        self.max_y - self.min_y + 1
    }
    fn cx(self) -> f32 {
        (self.min_x + self.max_x) as f32 / 2.0
    }
    fn cy(self) -> f32 {
        (self.min_y + self.max_y) as f32 / 2.0
    }
}

pub(super) fn digit_blobs(ink: &[bool], width: u32, height: u32) -> Vec<Blob> {
    let dilated = dilate(ink, width, height);
    let mut blobs = components(&dilated, width, height);
    blobs.retain(|blob| looks_like_digit(*blob, width, height));
    let tallest = blobs.iter().map(|blob| blob.height()).max().unwrap_or(0);
    blobs.retain(|blob| blob.height() * 2 >= tallest);
    blobs
}

fn looks_like_digit(blob: Blob, width: u32, height: u32) -> bool {
    let w = blob.width();
    let h = blob.height();
    if h < 12 || w < 3 {
        return false;
    }
    if h > height / 2 || w > width / 2 {
        return false;
    }
    let aspect = w as f32 / h as f32;
    (0.08..=1.15).contains(&aspect)
}

pub(super) fn stacked_rows(blobs: &[Blob]) -> Vec<Vec<Blob>> {
    if blobs.len() < 6 {
        return Vec::new();
    }
    let mut items = blobs.to_vec();
    items.sort_by(|left, right| left.cy().total_cmp(&right.cy()));
    let mut rows: Vec<Vec<Blob>> = Vec::new();
    for blob in items {
        if let Some(row) = rows.last_mut() {
            let mean_y = row.iter().map(|item| item.cy()).sum::<f32>() / row.len() as f32;
            let mean_h =
                row.iter().map(|item| item.height() as f32).sum::<f32>() / row.len() as f32;
            if (blob.cy() - mean_y).abs() <= mean_h * 0.55 {
                row.push(blob);
                continue;
            }
        }
        rows.push(vec![blob]);
    }
    for row in &mut rows {
        row.sort_by(|left, right| left.cx().total_cmp(&right.cx()));
        if row.len() > 3 {
            let skip = row.len() - 3;
            row.drain(0..skip);
        }
    }
    rows.retain(|row| (2..=3).contains(&row.len()) && row_aligned(row));
    best_triple(&rows)
}

fn row_aligned(row: &[Blob]) -> bool {
    let heights: Vec<u32> = row.iter().map(|blob| blob.height()).collect();
    let max_h = *heights.iter().max().unwrap_or(&1);
    let min_h = *heights.iter().min().unwrap_or(&1);
    max_h <= min_h.saturating_mul(2)
}

fn best_triple(rows: &[Vec<Blob>]) -> Vec<Vec<Blob>> {
    if rows.len() < 3 {
        return Vec::new();
    }
    let mut best: Option<(f32, usize)> = None;
    for start in 0..=rows.len() - 3 {
        let triple = &rows[start..start + 3];
        let score = triple_score(triple);
        if score <= 0.0 {
            continue;
        }
        if best.is_none_or(|(best_score, _)| score > best_score) {
            best = Some((score, start));
        }
    }
    match best {
        Some((_, start)) => rows[start..start + 3].to_vec(),
        None => Vec::new(),
    }
}

fn triple_score(rows: &[Vec<Blob>]) -> f32 {
    let sys_h = mean_height(&rows[0]);
    let dia_h = mean_height(&rows[1]);
    let pulse_h = mean_height(&rows[2]);
    if sys_h < 12.0 || dia_h < 12.0 || pulse_h < 10.0 {
        return 0.0;
    }
    if (sys_h - dia_h).abs() > sys_h.max(dia_h) * 0.35 {
        return 0.0;
    }
    if pulse_h > sys_h * 1.15 || pulse_h < sys_h * 0.45 {
        return 0.0;
    }
    let sys_right = rows[0].last().map(|blob| blob.max_x).unwrap_or(0) as f32;
    let dia_right = rows[1].last().map(|blob| blob.max_x).unwrap_or(0) as f32;
    let pulse_right = rows[2].last().map(|blob| blob.max_x).unwrap_or(0) as f32;
    let right_span = (sys_right - dia_right)
        .abs()
        .max((dia_right - pulse_right).abs());
    if right_span > sys_h * 1.4 {
        return 0.0;
    }
    let gap1 = rows[1][0].cy() - rows[0][0].cy();
    let gap2 = rows[2][0].cy() - rows[1][0].cy();
    if gap1 < sys_h * 0.7 || gap2 < pulse_h * 0.7 {
        return 0.0;
    }
    sys_h + dia_h + pulse_h - right_span
}

fn mean_height(row: &[Blob]) -> f32 {
    row.iter().map(|blob| blob.height() as f32).sum::<f32>() / row.len() as f32
}

pub(super) fn decode_digit(gray: &[u8], width: u32, height: u32, blob: &Blob) -> Option<u8> {
    let min_x = blob.min_x.saturating_sub(1);
    let min_y = blob.min_y.saturating_sub(1);
    let max_x = (blob.max_x + 1).min(width - 1);
    let max_y = (blob.max_y + 1).min(height - 1);
    let box_w = (max_x - min_x + 1) as f32;
    let box_h = (max_y - min_y + 1) as f32;
    if box_w < 3.0 || box_h < 8.0 {
        return None;
    }

    if blob.width() * 5 < blob.height() * 2 {
        return Some(1);
    }

    let mut darkness = [0.0_f32; 7];
    let regions = [
        (0.22, 0.02, 0.78, 0.20),
        (0.70, 0.16, 0.98, 0.48),
        (0.70, 0.52, 0.98, 0.84),
        (0.22, 0.80, 0.78, 0.98),
        (0.02, 0.52, 0.30, 0.84),
        (0.02, 0.16, 0.30, 0.48),
        (0.22, 0.40, 0.78, 0.60),
    ];
    for (index, region) in regions.iter().enumerate() {
        darkness[index] =
            region_darkness(gray, width, height, (min_x, min_y, box_w, box_h), *region);
    }
    let max_d = darkness.iter().copied().fold(0.0_f32, f32::max);
    let min_d = darkness.iter().copied().fold(1.0_f32, f32::min);
    let mean_d = darkness.iter().sum::<f32>() / 7.0;
    if min_d >= 0.28 && mean_d >= 0.32 {
        return Some(8);
    }
    if max_d - min_d < 0.08 {
        return None;
    }
    let cut = min_d + (max_d - min_d) * 0.45;
    let mut mask = 0u8;
    for (index, value) in darkness.iter().enumerate() {
        if *value >= cut {
            mask |= 1 << (6 - index);
        }
    }
    mask_to_digit(mask).or_else(|| nearest_digit(&darkness, min_d))
}

fn mask_to_digit(mask: u8) -> Option<u8> {
    const MAP: [(u8, u8); 10] = [
        (0b1111110, 0),
        (0b0110000, 1),
        (0b1101101, 2),
        (0b1111001, 3),
        (0b0110011, 4),
        (0b1011011, 5),
        (0b1011111, 6),
        (0b1110000, 7),
        (0b1111111, 8),
        (0b1111011, 9),
    ];
    if let Some((_, digit)) = MAP.iter().find(|(bits, _)| *bits == mask) {
        return Some(*digit);
    }
    let mut best = None;
    let mut best_dist = 3u32;
    let mut ties = 0u32;
    for (bits, digit) in MAP {
        let dist = (bits ^ mask).count_ones();
        if dist < best_dist {
            best_dist = dist;
            best = Some(digit);
            ties = 1;
        } else if dist == best_dist {
            ties += 1;
        }
    }
    if best_dist <= 1 && ties == 1 {
        best
    } else {
        None
    }
}

fn nearest_digit(darkness: &[f32; 7], floor: f32) -> Option<u8> {
    const MAP: [u8; 10] = [
        0b1111110, 0b0110000, 0b1101101, 0b1111001, 0b0110011, 0b1011011, 0b1011111, 0b1110000,
        0b1111111, 0b1111011,
    ];
    let mut adjusted = [0.0_f32; 7];
    for (index, value) in darkness.iter().enumerate() {
        adjusted[index] = (*value - floor).max(0.0);
    }
    let mut best = None;
    let mut best_score = f32::MIN;
    let mut second = f32::MIN;
    for (digit, bits) in MAP.iter().enumerate() {
        let mut score = 0.0;
        for (index, value) in adjusted.iter().enumerate() {
            if bits & (1 << (6 - index)) != 0 {
                score += *value;
            } else {
                score -= *value;
            }
        }
        if score > best_score {
            second = best_score;
            best_score = score;
            best = Some(digit as u8);
        } else if score > second {
            second = score;
        }
    }
    if best_score - second >= 0.08 {
        best
    } else {
        None
    }
}

fn region_darkness(
    gray: &[u8],
    width: u32,
    height: u32,
    bounds: (u32, u32, f32, f32),
    region: (f32, f32, f32, f32),
) -> f32 {
    let (min_x, min_y, box_w, box_h) = bounds;
    let x0 = min_x + (region.0 * box_w) as u32;
    let y0 = min_y + (region.1 * box_h) as u32;
    let x1 = (min_x + (region.2 * box_w) as u32).min(width - 1);
    let y1 = (min_y + (region.3 * box_h) as u32).min(height - 1);
    if x1 <= x0 || y1 <= y0 {
        return 0.0;
    }
    let mut sum = 0u32;
    let mut count = 0u32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            sum += u32::from(gray[(y * width + x) as usize]);
            count += 1;
        }
    }
    if count == 0 {
        0.0
    } else {
        1.0 - (sum as f32 / count as f32) / 255.0
    }
}
