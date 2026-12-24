//! Synthetic A&D UA-780 frames for the on-device reader tests.

const SEGMENTS: [[bool; 7]; 10] = [
    [true, true, true, true, true, true, false],
    [false, true, true, false, false, false, false],
    [true, true, false, true, true, false, true],
    [true, true, true, true, false, false, true],
    [false, true, true, false, false, true, true],
    [true, false, true, true, false, true, true],
    [true, false, true, true, true, true, true],
    [true, true, true, false, false, false, false],
    [true, true, true, true, true, true, true],
    [true, true, true, true, false, true, true],
];

pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub fn ua780(systolic: u16, diastolic: u16, pulse: u16) -> Frame {
    let mut frame = Frame {
        width: 420,
        height: 540,
        rgba: vec![0; 420 * 540 * 4],
    };
    fill(&mut frame, 0, 0, 420, 540, [46, 48, 52, 255]);
    fill(&mut frame, 36, 42, 348, 430, [176, 190, 164, 255]);
    who_bars(&mut frame);
    labels(&mut frame);
    draw_value(&mut frame, systolic, 292, 78, 46, 78);
    draw_value(&mut frame, diastolic, 292, 196, 46, 78);
    draw_value(&mut frame, pulse, 292, 318, 34, 56);
    ghost_icons(&mut frame);
    frame
}

pub fn blank() -> Frame {
    let mut frame = Frame {
        width: 200,
        height: 200,
        rgba: vec![0; 200 * 200 * 4],
    };
    fill(&mut frame, 0, 0, 200, 200, [180, 180, 180, 255]);
    frame
}

pub fn noise() -> Frame {
    let mut frame = blank();
    for (index, pixel) in frame.rgba.chunks_exact_mut(4).enumerate() {
        let value = ((index * 37) % 251) as u8;
        pixel[0] = value;
        pixel[1] = value.wrapping_mul(3);
        pixel[2] = value.wrapping_add(40);
    }
    frame
}

pub fn rotate(frame: &Frame, degrees: f32) -> Frame {
    let radians = degrees.to_radians();
    let cos = radians.cos();
    let sin = radians.sin();
    let cx = (frame.width as f32 - 1.0) / 2.0;
    let cy = (frame.height as f32 - 1.0) / 2.0;
    let mut out = Frame {
        width: frame.width,
        height: frame.height,
        rgba: vec![0; frame.rgba.len()],
    };
    for y in 0..frame.height {
        for x in 0..frame.width {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let src_x = cx + dx * cos + dy * sin;
            let src_y = cy - dx * sin + dy * cos;
            let color = if src_x < 0.0
                || src_y < 0.0
                || src_x >= frame.width as f32 - 1.0
                || src_y >= frame.height as f32 - 1.0
            {
                [46, 48, 52, 255]
            } else {
                sample_rgba(frame, src_x, src_y)
            };
            put(&mut out, x, y, color);
        }
    }
    out
}

pub fn blur(frame: &Frame) -> Frame {
    let mut out = Frame {
        width: frame.width,
        height: frame.height,
        rgba: frame.rgba.clone(),
    };
    for y in 1..frame.height - 1 {
        for x in 1..frame.width - 1 {
            let mut sum = [0u32; 3];
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let color = get(frame, (x as i32 + dx) as u32, (y as i32 + dy) as u32);
                    sum[0] += u32::from(color[0]);
                    sum[1] += u32::from(color[1]);
                    sum[2] += u32::from(color[2]);
                }
            }
            put(
                &mut out,
                x,
                y,
                [
                    (sum[0] / 9) as u8,
                    (sum[1] / 9) as u8,
                    (sum[2] / 9) as u8,
                    255,
                ],
            );
        }
    }
    out
}

fn who_bars(frame: &mut Frame) {
    for index in 0..6 {
        let y = 90 + index * 42;
        fill(frame, 58, y, 22, 28, [92, 108, 86, 255]);
    }
}

fn labels(frame: &mut Frame) {
    fill(frame, 96, 86, 54, 10, [70, 82, 68, 255]);
    fill(frame, 96, 204, 54, 10, [70, 82, 68, 255]);
    fill(frame, 96, 322, 70, 10, [70, 82, 68, 255]);
}

fn ghost_icons(frame: &mut Frame) {
    fill(frame, 300, 48, 18, 14, [88, 102, 80, 255]);
    fill(frame, 70, 48, 16, 12, [88, 102, 80, 255]);
}

fn draw_value(frame: &mut Frame, value: u16, right: u32, top: u32, digit_w: u32, digit_h: u32) {
    let text = value.to_string();
    let gap = digit_w / 6;
    let total = text.len() as u32 * digit_w + (text.len() as u32 - 1) * gap;
    let mut x = right.saturating_sub(total);
    for ch in text.chars() {
        let digit = ch.to_digit(10).unwrap() as usize;
        draw_digit(frame, digit, x, top, digit_w, digit_h);
        x += digit_w + gap;
    }
}

fn draw_digit(frame: &mut Frame, digit: usize, x: u32, y: u32, w: u32, h: u32) {
    let on = SEGMENTS[digit];
    let t = (w / 6).max(3);
    let ink = [28, 36, 32, 255];
    let ghost = [150, 164, 142, 255];
    let segs = [
        (x + t, y, w - 2 * t, t),
        (x + w - t, y + t, t, h / 2 - t),
        (x + w - t, y + h / 2, t, h / 2 - t),
        (x + t, y + h - t, w - 2 * t, t),
        (x, y + h / 2, t, h / 2 - t),
        (x, y + t, t, h / 2 - t),
        (x + t, y + h / 2 - t / 2, w - 2 * t, t),
    ];
    for (index, (sx, sy, sw, sh)) in segs.iter().enumerate() {
        fill(
            frame,
            *sx,
            *sy,
            *sw,
            *sh,
            if on[index] { ink } else { ghost },
        );
    }
}

fn fill(frame: &mut Frame, x: u32, y: u32, w: u32, h: u32, color: [u8; 4]) {
    for py in y..y.saturating_add(h).min(frame.height) {
        for px in x..x.saturating_add(w).min(frame.width) {
            put(frame, px, py, color);
        }
    }
}

fn put(frame: &mut Frame, x: u32, y: u32, color: [u8; 4]) {
    let index = ((y * frame.width + x) * 4) as usize;
    frame.rgba[index..index + 4].copy_from_slice(&color);
}

fn get(frame: &Frame, x: u32, y: u32) -> [u8; 4] {
    let index = ((y * frame.width + x) * 4) as usize;
    [
        frame.rgba[index],
        frame.rgba[index + 1],
        frame.rgba[index + 2],
        frame.rgba[index + 3],
    ]
}

fn sample_rgba(frame: &Frame, x: f32, y: f32) -> [u8; 4] {
    get(frame, x.round() as u32, y.round() as u32)
}
