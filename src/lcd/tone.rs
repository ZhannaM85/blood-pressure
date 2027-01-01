//! Lighting helpers: glare suppression and extra thresholds.

pub(super) fn has_glare(gray: &[u8]) -> bool {
    let bright = gray.iter().filter(|value| **value >= 230).count();
    bright * 40 > gray.len()
}

pub(super) fn suppress_glare(gray: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut out = gray.to_vec();
    for y in 0..height {
        for x in 0..width {
            let index = (y * width + x) as usize;
            let mut sum = 0u32;
            let mut count = 0u32;
            for dy in -3..=3 {
                for dx in -3..=3 {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0 || ny < 0 || nx >= width as i32 || ny >= height as i32 {
                        continue;
                    }
                    sum += u32::from(gray[(ny as u32 * width + nx as u32) as usize]);
                    count += 1;
                }
            }
            let Some(mean) = sum.checked_div(count) else {
                continue;
            };
            let value = u32::from(gray[index]);
            if value >= 220 || value > mean + 28 {
                out[index] = mean.min(value) as u8;
            }
        }
    }
    out
}

pub(super) fn extra_thresholds(gray: &[u8]) -> Vec<u8> {
    let mut hist = [0u32; 256];
    for value in gray {
        hist[*value as usize] += 1;
    }
    let mut ranked: Vec<(u32, u8)> = hist
        .iter()
        .enumerate()
        .map(|(value, count)| (*count, value as u8))
        .collect();
    ranked.sort_by_key(|left| std::cmp::Reverse(left.0));
    let mut cuts = Vec::new();
    if ranked.len() >= 2 {
        let mid = ((u16::from(ranked[0].1) + u16::from(ranked[1].1)) / 2) as u8;
        cuts.push(mid);
    }
    let mean = gray.iter().map(|value| u32::from(*value)).sum::<u32>() / gray.len().max(1) as u32;
    cuts.push(mean.saturating_sub(12) as u8);
    cuts.push((mean + 12).min(255) as u8);
    cuts
}
