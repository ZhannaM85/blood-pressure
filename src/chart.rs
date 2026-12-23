use crate::model::{Book, Reading, days_between, shift_days};

pub const WIDTH: f32 = 320.0;
pub const HEIGHT: f32 = 210.0;
pub const LEFT: f32 = 32.0;
pub const RIGHT: f32 = 292.0;
pub const TOP: f32 = 12.0;
pub const BOTTOM: f32 = 178.0;

#[derive(Clone, Debug, PartialEq)]
pub struct ChartPoint {
    pub reading: Reading,
    pub x: f32,
    pub sys_y: f32,
    pub dia_y: f32,
    pub pulse_y: Option<f32>,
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

    let pressure_min = ordered
        .iter()
        .map(|reading| reading.diastolic)
        .min()
        .unwrap_or(60)
        .min(book.settings.target_diastolic)
        .saturating_sub(10)
        .max(40);
    let pressure_max = ordered
        .iter()
        .map(|reading| reading.systolic)
        .max()
        .unwrap_or(140)
        .max(book.settings.target_systolic)
        .saturating_add(10)
        .min(250);
    let pulses: Vec<u16> = ordered.iter().filter_map(|reading| reading.pulse).collect();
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

    let points: Vec<ChartPoint> = ordered
        .iter()
        .map(|reading| ChartPoint {
            x: x_of(&reading.date, &reading.time, reading.slot, &start, &end),
            sys_y: y_of(reading.systolic, pressure_min, pressure_max),
            dia_y: y_of(reading.diastolic, pressure_min, pressure_max),
            pulse_y: reading.pulse.map(|pulse| y_of(pulse, pulse_min, pulse_max)),
            reading: reading.clone(),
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
    })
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
            .and_then(|date| days_between(date, &point.reading.date))
            .is_some_and(|delta| delta > 1);
        if current.is_empty() || gap {
            if !current.is_empty() {
                paths.push(current);
            }
            current = format!("M {:.1} {:.1}", point.x, y);
        } else {
            current.push_str(&format!(" L {:.1} {:.1}", point.x, y));
        }
        last_date = Some(point.reading.date.as_str());
    }
    if !current.is_empty() {
        paths.push(current);
    }
    paths
}

fn x_of(date: &str, time: &str, slot: crate::model::Slot, start: &str, end: &str) -> f32 {
    let span = days_between(start, end).unwrap_or(0).max(0) as f32 + 1.0;
    let day = days_between(start, date).unwrap_or(0).max(0) as f32;
    let frac = day_fraction(time, slot);
    LEFT + ((day + frac) / span) * (RIGHT - LEFT)
}

fn day_fraction(time: &str, slot: crate::model::Slot) -> f32 {
    let clock = if time.len() >= 5 {
        time
    } else {
        default_time(slot)
    };
    let hours = clock
        .get(0..2)
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(8.0);
    let minutes = clock
        .get(3..5)
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(0.0);
    ((hours * 60.0 + minutes) / 1440.0).clamp(0.0, 0.999)
}

fn default_time(slot: crate::model::Slot) -> &'static str {
    match slot {
        crate::model::Slot::Morning => "08:00",
        crate::model::Slot::Afternoon => "13:00",
        crate::model::Slot::Evening => "19:00",
        crate::model::Slot::Night => "22:00",
    }
}

fn y_of(value: u16, min: u16, max: u16) -> f32 {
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
mod tests {
    use super::*;
    use crate::model::{Book, Reading, Slot};

    fn reading(date: &str, slot: Slot, time: &str, systolic: u16, diastolic: u16) -> Reading {
        Reading {
            date: date.into(),
            slot,
            systolic,
            diastolic,
            pulse: Some(70),
            time: time.into(),
            note: String::new(),
        }
    }

    #[test]
    fn later_slot_time_sits_farther_right_on_the_same_day() {
        let mut book = Book::default();
        book.upsert(reading("2026-12-13", Slot::Morning, "08:00", 120, 80));
        book.upsert(reading("2026-12-13", Slot::Evening, "19:00", 124, 82));
        let chart = build(&book, "2026-12-13", Some(7)).unwrap();
        assert!(chart.points[0].x < chart.points[1].x);
    }

    #[test]
    fn a_missing_day_breaks_the_line() {
        let mut book = Book::default();
        book.upsert(reading("2026-12-11", Slot::Morning, "08:00", 120, 80));
        book.upsert(reading("2026-12-13", Slot::Morning, "08:00", 122, 81));
        let chart = build(&book, "2026-12-13", Some(7)).unwrap();
        assert_eq!(chart.sys_segments.len(), 2);
        assert!(chart.sys_segments.iter().all(|path| !path.contains('L')));
    }
}
