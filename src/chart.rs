use std::collections::BTreeMap;

use crate::model::{Average, Book, Reading, average, days_between, shift_days};

pub const WIDTH: f32 = 320.0;
pub const HEIGHT: f32 = 242.0;
pub const LEFT: f32 = 40.0;
pub const RIGHT: f32 = 284.0;
pub const TOP: f32 = 12.0;
pub const BOTTOM: f32 = 178.0;

const LABEL_CHAR_W: f32 = 4.8;
const LABEL_GAP: f32 = 4.0;
const LABEL_EDGE: f32 = 4.0;

#[derive(Clone, Debug, PartialEq)]
pub struct ChartPoint {
    pub date: String,
    pub systolic: u16,
    pub diastolic: u16,
    pub pulse: Option<u16>,
    pub x: f32,
    pub sys_y: f32,
    pub dia_y: f32,
    pub pulse_y: Option<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DayMark {
    pub date: String,
    pub x: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AxisTick {
    pub date: String,
    pub x: f32,
    pub head: String,
    pub year: String,
    pub anchor: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScaleTick {
    pub value: u16,
    pub y: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChartModel {
    pub start: String,
    pub end: String,
    pub points: Vec<ChartPoint>,
    pub sys_segments: Vec<String>,
    pub dia_segments: Vec<String>,
    pub pulse_segments: Vec<String>,
    pub pressure_min: u16,
    pub pressure_max: u16,
    pub pulse_min: u16,
    pub pulse_max: u16,
    pub pressure_ticks: Vec<ScaleTick>,
    pub pulse_ticks: Vec<ScaleTick>,
    pub target_sys_y: f32,
    pub target_dia_y: f32,
}

pub fn build(book: &Book, today: &str, range: Option<u16>) -> Option<ChartModel> {
    let readings = match range {
        Some(days) => book.in_window(today, days),
        None => book.all_sorted(),
    };
    if readings.is_empty() {
        return None;
    }

    let mut ordered = readings;
    ordered.sort_by(|left, right| {
        left.date
            .cmp(&right.date)
            .then(left.time.cmp(&right.time))
            .then(left.slot.index().cmp(&right.slot.index()))
    });

    let (start, end) = match range {
        Some(days) => (
            shift_days(today, 1 - i32::from(days)).unwrap_or_else(|| today.to_string()),
            today.to_string(),
        ),
        None => (
            ordered
                .first()
                .map(|reading| reading.date.clone())
                .unwrap_or_else(|| today.to_string()),
            ordered
                .last()
                .map(|reading| reading.date.clone())
                .unwrap_or_else(|| today.to_string()),
        ),
    };

    let mut by_day: BTreeMap<String, Vec<Reading>> = BTreeMap::new();
    for reading in ordered {
        by_day
            .entry(reading.date.clone())
            .or_default()
            .push(reading);
    }

    let days: Vec<(String, Average)> = by_day
        .into_iter()
        .filter_map(|(date, day_readings)| average(&day_readings).map(|summary| (date, summary)))
        .collect();

    let pressure_min = days
        .iter()
        .map(|(_, summary)| summary.diastolic)
        .min()
        .unwrap_or(60)
        .min(book.settings.target_diastolic)
        .saturating_sub(10)
        .max(40);
    let pressure_max = days
        .iter()
        .map(|(_, summary)| summary.systolic)
        .max()
        .unwrap_or(140)
        .max(book.settings.target_systolic)
        .saturating_add(10)
        .min(250);
    let pulses: Vec<u16> = days
        .iter()
        .filter_map(|(_, summary)| summary.pulse)
        .collect();
    let pulse_min = pulses
        .iter()
        .copied()
        .min()
        .unwrap_or(50)
        .saturating_sub(8)
        .max(30);
    let pulse_max = pulses
        .iter()
        .copied()
        .max()
        .unwrap_or(90)
        .saturating_add(8)
        .min(220);

    let points: Vec<ChartPoint> = days
        .iter()
        .map(|(date, summary)| ChartPoint {
            x: x_of_day(date, &start, &end),
            sys_y: y_of(summary.systolic, pressure_min, pressure_max),
            dia_y: y_of(summary.diastolic, pressure_min, pressure_max),
            pulse_y: summary.pulse.map(|pulse| y_of(pulse, pulse_min, pulse_max)),
            date: date.clone(),
            systolic: summary.systolic,
            diastolic: summary.diastolic,
            pulse: summary.pulse,
        })
        .collect();

    Some(ChartModel {
        sys_segments: segments(&points, |point| Some(point.sys_y)),
        dia_segments: segments(&points, |point| Some(point.dia_y)),
        pulse_segments: segments(&points, |point| point.pulse_y),
        target_sys_y: y_of(book.settings.target_systolic, pressure_min, pressure_max),
        target_dia_y: y_of(book.settings.target_diastolic, pressure_min, pressure_max),
        start,
        end,
        points,
        pressure_min,
        pressure_max,
        pulse_min,
        pulse_max,
        pressure_ticks: scale_ticks(pressure_min, pressure_max),
        pulse_ticks: scale_ticks(pulse_min, pulse_max),
    })
}

pub fn scale_ticks(min: u16, max: u16) -> Vec<ScaleTick> {
    y_tick_values(min, max)
        .into_iter()
        .map(|value| ScaleTick {
            y: y_of(value, min, max),
            value,
        })
        .collect()
}

pub fn y_tick_values(min: u16, max: u16) -> Vec<u16> {
    if max <= min {
        return vec![min];
    }
    let span = max - min;
    let mut step = tick_step(span);
    loop {
        let ticks = ticks_with_step(min, max, step);
        if (5..=7).contains(&ticks.len()) {
            return ticks;
        }
        if ticks.len() > 7 {
            let next = next_step(step);
            if next == step {
                return thin_ticks(ticks, 7);
            }
            step = next;
            continue;
        }
        let smaller = prev_step(step);
        if smaller == step {
            return ticks;
        }
        step = smaller;
    }
}

fn ticks_with_step(min: u16, max: u16, step: u16) -> Vec<u16> {
    let mut ticks = vec![min];
    let mut value = min.saturating_add(step - (min % step));
    if min.is_multiple_of(step) {
        value = min.saturating_add(step);
    }
    while value < max {
        ticks.push(value);
        match value.checked_add(step) {
            Some(next) => value = next,
            None => break,
        }
    }
    while ticks.len() > 1 && ticks[1].saturating_sub(min).saturating_mul(2) < step {
        ticks.remove(1);
    }
    if ticks.last() != Some(&max) {
        while ticks.len() > 1
            && max
                .saturating_sub(*ticks.last().expect("tick"))
                .saturating_mul(2)
                < step
        {
            ticks.pop();
        }
        ticks.push(max);
    }
    ticks
}

fn thin_ticks(ticks: Vec<u16>, keep: usize) -> Vec<u16> {
    if ticks.len() <= keep {
        return ticks;
    }
    let last = ticks.len() - 1;
    (0..keep)
        .map(|index| ticks[index * last / (keep - 1)])
        .collect()
}

fn tick_step(span: u16) -> u16 {
    match span {
        0..=20 => 5,
        21..=50 => 10,
        51..=120 => 20,
        121..=220 => 40,
        _ => 50,
    }
}

fn next_step(step: u16) -> u16 {
    match step {
        0..=5 => 10,
        6..=10 => 20,
        11..=20 => 40,
        21..=40 => 50,
        _ => step.saturating_mul(2),
    }
}

fn prev_step(step: u16) -> u16 {
    match step {
        0..=5 => step,
        6..=10 => 5,
        11..=20 => 10,
        21..=40 => 20,
        _ => 40,
    }
}

pub fn day_marks(start: &str, end: &str) -> Vec<DayMark> {
    let Some(span) = days_between(start, end) else {
        return Vec::new();
    };
    if span < 0 {
        return Vec::new();
    }
    (0..=span)
        .filter_map(|offset| {
            let date = shift_days(start, offset)?;
            Some(DayMark {
                x: x_of_day(&date, start, end),
                date,
            })
        })
        .collect()
}

pub fn pick_axis_ticks(marks: &[DayMark], format_date: impl Fn(&str) -> String) -> Vec<AxisTick> {
    if marks.is_empty() {
        return Vec::new();
    }

    let candidates: Vec<Candidate> = marks
        .iter()
        .map(|mark| {
            let formatted = format_date(&mark.date);
            let (head, year) = split_formatted_date(&formatted);
            let width = tick_width(&head, &year);
            Candidate {
                date: mark.date.clone(),
                x: mark.x,
                head,
                year,
                width,
            }
        })
        .collect();

    if candidates.len() == 1 {
        return vec![fitted_tick(&candidates[0])];
    }

    let last_index = candidates.len() - 1;
    let mut chosen: Vec<AxisTick> = vec![fitted_tick(&candidates[0])];

    for candidate in candidates.iter().take(last_index).skip(1) {
        let tick = fitted_tick(candidate);
        let previous = chosen.last().expect("first tick");
        let last = fitted_tick(&candidates[last_index]);
        if !ticks_overlap(previous, &tick) && !ticks_overlap(&tick, &last) {
            chosen.push(tick);
        }
    }

    let last = fitted_tick(&candidates[last_index]);
    while chosen.len() > 1 && ticks_overlap(chosen.last().expect("tick"), &last) {
        chosen.pop();
    }
    if ticks_overlap(chosen.last().expect("first tick"), &last) {
        return chosen;
    }
    chosen.push(last);
    chosen
}

struct Candidate {
    date: String,
    x: f32,
    head: String,
    year: String,
    width: f32,
}

fn tick_from(candidate: &Candidate, anchor: &'static str) -> AxisTick {
    AxisTick {
        date: candidate.date.clone(),
        x: candidate.x,
        head: candidate.head.clone(),
        year: candidate.year.clone(),
        anchor,
    }
}

fn fitted_tick(candidate: &Candidate) -> AxisTick {
    let mut tick = tick_from(candidate, "middle");
    let (left, right) = tick_bounds(&tick, candidate.width);
    if left < LABEL_EDGE {
        tick.anchor = "start";
        tick.x = LABEL_EDGE;
    } else if right > WIDTH - LABEL_EDGE {
        tick.anchor = "end";
        tick.x = WIDTH - LABEL_EDGE;
    }
    tick
}

fn tick_width(head: &str, year: &str) -> f32 {
    let head_w = head.chars().count() as f32 * LABEL_CHAR_W;
    let year_w = year.chars().count() as f32 * LABEL_CHAR_W;
    head_w.max(year_w).max(18.0)
}

fn split_formatted_date(formatted: &str) -> (String, String) {
    match formatted.rsplit_once(' ') {
        Some((head, year)) if year.len() == 4 && year.bytes().all(|byte| byte.is_ascii_digit()) => {
            (head.to_string(), year.to_string())
        }
        _ => (formatted.to_string(), String::new()),
    }
}

fn tick_bounds(tick: &AxisTick, width: f32) -> (f32, f32) {
    match tick.anchor {
        "start" => (tick.x, tick.x + width),
        "end" => (tick.x - width, tick.x),
        _ => (tick.x - width / 2.0, tick.x + width / 2.0),
    }
}

fn ticks_overlap(left: &AxisTick, right: &AxisTick) -> bool {
    let left_w = tick_width(&left.head, &left.year);
    let right_w = tick_width(&right.head, &right.year);
    let (left_a, left_b) = tick_bounds(left, left_w);
    let (right_a, right_b) = tick_bounds(right, right_w);
    left_a < right_b + LABEL_GAP && right_a < left_b + LABEL_GAP
}

fn segments(points: &[ChartPoint], y_of_point: impl Fn(&ChartPoint) -> Option<f32>) -> Vec<String> {
    let mut paths = Vec::new();
    let mut current = String::new();
    let mut last_date: Option<&str> = None;
    for point in points {
        let Some(y) = y_of_point(point) else {
            if !current.is_empty() {
                paths.push(current);
                current = String::new();
            }
            last_date = None;
            continue;
        };
        let gap = last_date
            .and_then(|date| days_between(date, &point.date))
            .is_some_and(|delta| delta > 1);
        if current.is_empty() || gap {
            if !current.is_empty() {
                paths.push(current);
            }
            current = format!("M {:.1} {:.1}", point.x, y);
        } else {
            current.push_str(&format!(" L {:.1} {:.1}", point.x, y));
        }
        last_date = Some(point.date.as_str());
    }
    if !current.is_empty() {
        paths.push(current);
    }
    paths
}

pub fn x_of_day(date: &str, start: &str, end: &str) -> f32 {
    let span = days_between(start, end).unwrap_or(0).max(0) as f32 + 1.0;
    let day = days_between(start, date).unwrap_or(0).max(0) as f32;
    LEFT + ((day + 0.5) / span) * (RIGHT - LEFT)
}

pub fn y_of(value: u16, min: u16, max: u16) -> f32 {
    let span = f32::from(max.saturating_sub(min).max(1));
    let ratio = (f32::from(value.saturating_sub(min)) / span).clamp(0.0, 1.0);
    BOTTOM - ratio * (BOTTOM - TOP)
}

pub fn tooltip_origin(x: f32, y: f32) -> (f32, f32) {
    let left = (x - 70.0).clamp(4.0, WIDTH - 148.0);
    let top = if y > 90.0 { y - 86.0 } else { y + 12.0 };
    (left, top.clamp(4.0, HEIGHT - 78.0))
}

#[cfg(test)]
#[path = "chart_tests.rs"]
mod tests;
