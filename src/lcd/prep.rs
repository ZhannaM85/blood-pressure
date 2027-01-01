use super::decode::Blob;

const MAX_SIDE: u32 = 720;

pub(super) fn thresholds(gray: &[u8], width: u32, height: u32) -> Vec<Vec<bool>> {
    let mut out = Vec::new();
    let otsu = otsu_threshold(gray);
    out.push(binarize(gray, otsu, false));
    out.push(binarize(gray, otsu, true));
    out.push(adaptive(gray, width, height, false));
    out.push(adaptive(gray, width, height, true));
    out
}

pub(super) fn extra_binaries(gray: &[u8], width: u32, height: u32) -> Vec<Vec<bool>> {
    let mut out = thresholds(gray, width, height);
    let otsu = otsu_threshold(gray);
    out.push(binarize(gray, otsu.saturating_sub(18), false));
    out.push(binarize(gray, otsu.saturating_add(18), false));
    for cut in super::tone::extra_thresholds(gray) {
        out.push(binarize(gray, cut, false));
    }
    out
}

fn binarize(gray: &[u8], threshold: u8, invert: bool) -> Vec<bool> {
    gray.iter()
        .map(|value| {
            let ink = *value < threshold;
            if invert { !ink } else { ink }
        })
        .collect()
}

fn adaptive(gray: &[u8], width: u32, height: u32, invert: bool) -> Vec<bool> {
    let radius = ((width.min(height) / 16).max(6)) as i32;
    let integral = integral_image(gray, width, height);
    let mut ink = vec![false; gray.len()];
    for y in 0..height {
        for x in 0..width {
            let x0 = x.saturating_sub(radius as u32);
            let y0 = y.saturating_sub(radius as u32);
            let x1 = (x + radius as u32).min(width - 1);
            let y1 = (y + radius as u32).min(height - 1);
            let count = (x1 - x0 + 1) * (y1 - y0 + 1);
            let sum = rect_sum(&integral, width, x0, y0, x1, y1);
            let mean = (sum / count) as u8;
            let value = gray[(y * width + x) as usize];
            let dark = u16::from(value) + 8 < u16::from(mean);
            ink[(y * width + x) as usize] = if invert { !dark } else { dark };
        }
    }
    ink
}

fn integral_image(gray: &[u8], width: u32, height: u32) -> Vec<u32> {
    let mut integral = vec![0u32; ((width + 1) * (height + 1)) as usize];
    for y in 0..height {
        let mut row = 0u32;
        for x in 0..width {
            row += u32::from(gray[(y * width + x) as usize]);
            let above = integral[(y * (width + 1) + (x + 1)) as usize];
            integral[((y + 1) * (width + 1) + (x + 1)) as usize] = above + row;
        }
    }
    integral
}

fn rect_sum(integral: &[u32], width: u32, x0: u32, y0: u32, x1: u32, y1: u32) -> u32 {
    let stride = width + 1;
    let a = integral[(y0 * stride + x0) as usize];
    let b = integral[(y0 * stride + (x1 + 1)) as usize];
    let c = integral[((y1 + 1) * stride + x0) as usize];
    let d = integral[((y1 + 1) * stride + (x1 + 1)) as usize];
    d + a - b - c
}

fn otsu_threshold(gray: &[u8]) -> u8 {
    let mut hist = [0u32; 256];
    for value in gray {
        hist[*value as usize] += 1;
    }
    let total = gray.len() as f32;
    let mut sum = 0.0;
    for (value, count) in hist.iter().enumerate() {
        sum += value as f32 * *count as f32;
    }
    let mut sum_b = 0.0;
    let mut weight_b = 0.0;
    let mut best = 0.0;
    let mut threshold = 127u8;
    for (value, count) in hist.iter().enumerate() {
        weight_b += *count as f32;
        if weight_b == 0.0 {
            continue;
        }
        let weight_f = total - weight_b;
        if weight_f == 0.0 {
            break;
        }
        sum_b += value as f32 * *count as f32;
        let mean_b = sum_b / weight_b;
        let mean_f = (sum - sum_b) / weight_f;
        let between = weight_b * weight_f * (mean_b - mean_f) * (mean_b - mean_f);
        if between > best {
            best = between;
            threshold = value as u8;
        }
    }
    threshold
}

pub(super) fn dilate(ink: &[bool], width: u32, height: u32) -> Vec<bool> {
    let mut out = ink.to_vec();
    for y in 0..height {
        for x in 0..width {
            if !ink[(y * width + x) as usize] {
                continue;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx >= 0 && ny >= 0 && nx < width as i32 && ny < height as i32 {
                        out[(ny as u32 * width + nx as u32) as usize] = true;
                    }
                }
            }
        }
    }
    out
}

pub(super) fn components(ink: &[bool], width: u32, height: u32) -> Vec<Blob> {
    let mut seen = vec![false; ink.len()];
    let mut blobs = Vec::new();
    let mut stack = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let start = (y * width + x) as usize;
            if !ink[start] || seen[start] {
                continue;
            }
            seen[start] = true;
            stack.push((x, y));
            let mut blob = Blob {
                min_x: x,
                min_y: y,
                max_x: x,
                max_y: y,
            };
            let mut area = 0u32;
            while let Some((cx, cy)) = stack.pop() {
                area += 1;
                blob.min_x = blob.min_x.min(cx);
                blob.min_y = blob.min_y.min(cy);
                blob.max_x = blob.max_x.max(cx);
                blob.max_y = blob.max_y.max(cy);
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let nx = cx as i32 + dx;
                        let ny = cy as i32 + dy;
                        if nx < 0 || ny < 0 || nx >= width as i32 || ny >= height as i32 {
                            continue;
                        }
                        let index = (ny as u32 * width + nx as u32) as usize;
                        if ink[index] && !seen[index] {
                            seen[index] = true;
                            stack.push((nx as u32, ny as u32));
                        }
                    }
                }
            }
            if area >= 18 {
                blobs.push(blob);
            }
        }
    }
    blobs
}

pub(super) fn downscale_gray(width: u32, height: u32, rgba: &[u8]) -> (Vec<u8>, u32, u32) {
    let scale = (MAX_SIDE as f32 / width.max(height) as f32).min(1.0);
    let out_w = ((width as f32 * scale).round() as u32).max(1);
    let out_h = ((height as f32 * scale).round() as u32).max(1);
    let mut gray = vec![0u8; (out_w * out_h) as usize];
    for y in 0..out_h {
        let src_y = ((y as f32 + 0.5) / scale).min(height as f32 - 1.0) as u32;
        for x in 0..out_w {
            let src_x = ((x as f32 + 0.5) / scale).min(width as f32 - 1.0) as u32;
            let index = ((src_y * width + src_x) * 4) as usize;
            let r = u32::from(rgba[index]);
            let g = u32::from(rgba[index + 1]);
            let b = u32::from(rgba[index + 2]);
            gray[(y * out_w + x) as usize] = ((r * 77 + g * 150 + b * 29) >> 8) as u8;
        }
    }
    (gray, out_w, out_h)
}

pub(super) fn stretch(gray: &[u8]) -> Vec<u8> {
    let mut hist = [0u32; 256];
    for value in gray {
        hist[*value as usize] += 1;
    }
    let total = gray.len() as u32;
    let low_target = total / 50;
    let high_target = total - total / 50;
    let mut seen = 0u32;
    let mut low = 0u8;
    let mut high = 255u8;
    for (value, count) in hist.iter().enumerate() {
        seen += *count;
        if seen >= low_target {
            low = value as u8;
            break;
        }
    }
    seen = 0;
    for (value, count) in hist.iter().enumerate() {
        seen += *count;
        if seen >= high_target {
            high = value as u8;
            break;
        }
    }
    if high <= low {
        return gray.to_vec();
    }
    let span = u32::from(high - low);
    gray.iter()
        .map(|value| {
            let clipped = (*value).clamp(low, high);
            (((u32::from(clipped - low)) * 255) / span) as u8
        })
        .collect()
}

pub(super) fn rotate(gray: &[u8], width: u32, height: u32, degrees: f32) -> (Vec<u8>, u32, u32) {
    let radians = degrees.to_radians();
    let cos = radians.cos();
    let sin = radians.sin();
    let cx = (width as f32 - 1.0) / 2.0;
    let cy = (height as f32 - 1.0) / 2.0;
    let fill = median(gray);
    let mut out = vec![fill; gray.len()];
    for y in 0..height {
        for x in 0..width {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let src_x = cx + dx * cos + dy * sin;
            let src_y = cy - dx * sin + dy * cos;
            if src_x < 0.0
                || src_y < 0.0
                || src_x >= width as f32 - 1.0
                || src_y >= height as f32 - 1.0
            {
                continue;
            }
            out[(y * width + x) as usize] = sample(gray, width, src_x, src_y);
        }
    }
    (out, width, height)
}

fn sample(gray: &[u8], width: u32, x: f32, y: f32) -> u8 {
    let x0 = x.floor() as u32;
    let y0 = y.floor() as u32;
    let x1 = x0 + 1;
    let y1 = y0 + 1;
    let tx = x - x0 as f32;
    let ty = y - y0 as f32;
    let p00 = f32::from(gray[(y0 * width + x0) as usize]);
    let p10 = f32::from(gray[(y0 * width + x1) as usize]);
    let p01 = f32::from(gray[(y1 * width + x0) as usize]);
    let p11 = f32::from(gray[(y1 * width + x1) as usize]);
    let top = p00 + (p10 - p00) * tx;
    let bottom = p01 + (p11 - p01) * tx;
    (top + (bottom - top) * ty).round() as u8
}

fn median(gray: &[u8]) -> u8 {
    let mut hist = [0u32; 256];
    for value in gray {
        hist[*value as usize] += 1;
    }
    let mid = gray.len() as u32 / 2;
    let mut seen = 0u32;
    for (value, count) in hist.iter().enumerate() {
        seen += *count;
        if seen >= mid {
            return value as u8;
        }
    }
    127
}
