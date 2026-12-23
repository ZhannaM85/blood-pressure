use serde::{Deserialize, Serialize};

pub const SLOTS: [Slot; 4] = [Slot::Morning, Slot::Afternoon, Slot::Evening, Slot::Night];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Slot {
    Morning,
    Afternoon,
    Evening,
    Night,
}

impl Slot {
    pub fn as_str(self) -> &'static str {
        match self {
            Slot::Morning => "morning",
            Slot::Afternoon => "afternoon",
            Slot::Evening => "evening",
            Slot::Night => "night",
        }
    }

    pub fn index(self) -> u8 {
        match self {
            Slot::Morning => 0,
            Slot::Afternoon => 1,
            Slot::Evening => 2,
            Slot::Night => 3,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reading {
    pub date: String,
    pub slot: Slot,
    pub systolic: u16,
    pub diastolic: u16,
    pub pulse: Option<u16>,
    pub time: String,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub locale: Option<String>,
    #[serde(default = "default_target_sys")]
    pub target_systolic: u16,
    #[serde(default = "default_target_dia")]
    pub target_diastolic: u16,
    #[serde(default)]
    pub export_name: String,
}

fn default_target_sys() -> u16 {
    130
}

fn default_target_dia() -> u16 {
    80
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            locale: None,
            target_systolic: 130,
            target_diastolic: 80,
            export_name: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Book {
    pub version: u32,
    pub readings: Vec<Reading>,
    pub settings: Settings,
}

impl Default for Book {
    fn default() -> Self {
        Self {
            version: 1,
            readings: Vec::new(),
            settings: Settings::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ok,
    Above,
    VeryHigh,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Average {
    pub systolic: u16,
    pub diastolic: u16,
    pub pulse: Option<u16>,
    pub count: usize,
}

pub fn validate(systolic: u16, diastolic: u16, pulse: Option<u16>) -> bool {
    (70..=250).contains(&systolic)
        && (40..=150).contains(&diastolic)
        && systolic > diastolic
        && pulse.is_none_or(|pulse| (30..=220).contains(&pulse))
}

pub fn status(reading: &Reading, target_systolic: u16, target_diastolic: u16) -> Status {
    if reading.systolic > 180 || reading.diastolic > 120 {
        Status::VeryHigh
    } else if reading.systolic >= target_systolic || reading.diastolic >= target_diastolic {
        Status::Above
    } else {
        Status::Ok
    }
}

pub fn days_between(from: &str, to: &str) -> Option<i32> {
    Some(civil_to_days(to)? - civil_to_days(from)?)
}

pub fn shift_days(date: &str, days: i32) -> Option<String> {
    let shifted = civil_to_days(date)? + days;
    Some(days_to_civil(shifted))
}

pub fn in_last_days(date: &str, today: &str, days: u16) -> bool {
    let Some(delta) = days_between(date, today) else {
        return false;
    };
    delta >= 0 && delta < i32::from(days)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertKind {
    Urgent,
    Soon,
    Info,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Alert {
    VeryHigh { systolic: u16, diastolic: u16 },
    RepeatedHigh { count: usize },
    Rising { systolic: i16, diastolic: i16 },
    AverageHigh { systolic: u16, diastolic: u16 },
    Low { systolic: u16, diastolic: u16 },
}

impl Alert {
    pub fn kind(&self) -> AlertKind {
        match self {
            Alert::VeryHigh { .. } => AlertKind::Urgent,
            Alert::RepeatedHigh { .. } | Alert::Rising { .. } | Alert::AverageHigh { .. } => {
                AlertKind::Soon
            }
            Alert::Low { .. } => AlertKind::Info,
        }
    }
}

pub fn current_alert(book: &Book, today: &str) -> Option<Alert> {
    let week = book.in_window(today, 7);
    if let Some(reading) = week
        .iter()
        .find(|reading| reading.systolic >= 180 || reading.diastolic >= 120)
    {
        return Some(Alert::VeryHigh {
            systolic: reading.systolic,
            diastolic: reading.diastolic,
        });
    }

    let high_count = week
        .iter()
        .filter(|reading| reading.systolic >= 160 || reading.diastolic >= 100)
        .count();
    if high_count >= 3 {
        return Some(Alert::RepeatedHigh { count: high_count });
    }

    let previous: Vec<Reading> = book
        .readings
        .iter()
        .filter(|reading| in_previous_week(&reading.date, today))
        .cloned()
        .collect();
    if week.len() >= 6
        && previous.len() >= 6
        && let (Some(now), Some(before)) = (average(&week), average(&previous))
    {
        let systolic = now.systolic as i16 - before.systolic as i16;
        let diastolic = now.diastolic as i16 - before.diastolic as i16;
        if systolic >= 10 || diastolic >= 5 {
            return Some(Alert::Rising {
                systolic,
                diastolic,
            });
        }
    }

    if let Some(summary) = average(&week)
        && (summary.systolic >= 135 || summary.diastolic >= 85)
    {
        return Some(Alert::AverageHigh {
            systolic: summary.systolic,
            diastolic: summary.diastolic,
        });
    }

    week.iter()
        .find(|reading| reading.systolic < 90 || reading.diastolic < 60)
        .map(|reading| Alert::Low {
            systolic: reading.systolic,
            diastolic: reading.diastolic,
        })
}

fn in_previous_week(date: &str, today: &str) -> bool {
    let Some(delta) = days_between(date, today) else {
        return false;
    };
    (7..14).contains(&delta)
}

pub fn average(readings: &[Reading]) -> Option<Average> {
    if readings.is_empty() {
        return None;
    }
    let count = readings.len();
    let systolic = mean(
        readings.iter().map(|reading| u32::from(reading.systolic)),
        count,
    );
    let diastolic = mean(
        readings.iter().map(|reading| u32::from(reading.diastolic)),
        count,
    );
    let pulses: Vec<u32> = readings
        .iter()
        .filter_map(|reading| reading.pulse.map(u32::from))
        .collect();
    let pulse = if pulses.is_empty() {
        None
    } else {
        Some(mean(pulses.into_iter(), pulses_len(readings)))
    };
    Some(Average {
        systolic,
        diastolic,
        pulse,
        count,
    })
}

fn pulses_len(readings: &[Reading]) -> usize {
    readings
        .iter()
        .filter(|reading| reading.pulse.is_some())
        .count()
}

fn mean(values: impl Iterator<Item = u32>, count: usize) -> u16 {
    let sum: u32 = values.sum();
    let rounded = (sum + (count as u32 / 2)) / count as u32;
    rounded as u16
}

fn civil_to_days(date: &str) -> Option<i32> {
    let mut parts = date.split('-');
    let year: i32 = parts.next()?.parse().ok()?;
    let month: u32 = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let year = year as i64;
    let month = month as i64;
    let day = day as i64;
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146097 + doe - 719468) as i32)
}

fn days_to_civil(days: i32) -> String {
    let z = days as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = mp + if mp < 10 { 3 } else { -9 };
    let year = year + if month <= 2 { 1 } else { 0 };
    format!("{year:04}-{month:02}-{day:02}")
}

impl Book {
    pub fn reading(&self, date: &str, slot: Slot) -> Option<&Reading> {
        self.readings
            .iter()
            .find(|reading| reading.date == date && reading.slot == slot)
    }

    pub fn upsert(&mut self, reading: Reading) {
        if let Some(existing) = self
            .readings
            .iter_mut()
            .find(|item| item.date == reading.date && item.slot == reading.slot)
        {
            *existing = reading;
        } else {
            self.readings.push(reading);
        }
    }

    pub fn clear(&mut self, date: &str, slot: Slot) {
        self.readings
            .retain(|reading| !(reading.date == date && reading.slot == slot));
    }

    pub fn dates_desc(&self) -> Vec<String> {
        let mut dates: Vec<String> = self
            .readings
            .iter()
            .map(|reading| reading.date.clone())
            .collect();
        dates.sort();
        dates.dedup();
        dates.reverse();
        dates
    }

    pub fn in_window(&self, today: &str, days: u16) -> Vec<Reading> {
        let mut readings: Vec<Reading> = self
            .readings
            .iter()
            .filter(|reading| in_last_days(&reading.date, today, days))
            .cloned()
            .collect();
        Self::sort_newest_first(&mut readings);
        readings
    }

    pub fn all_sorted(&self) -> Vec<Reading> {
        let mut readings = self.readings.clone();
        Self::sort_newest_first(&mut readings);
        readings
    }

    fn sort_newest_first(readings: &mut [Reading]) {
        readings.sort_by(|left, right| {
            right
                .date
                .cmp(&left.date)
                .then(left.slot.index().cmp(&right.slot.index()))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(
        date: &str,
        slot: Slot,
        systolic: u16,
        diastolic: u16,
        pulse: Option<u16>,
    ) -> Reading {
        Reading {
            date: date.into(),
            slot,
            systolic,
            diastolic,
            pulse,
            time: "08:00".into(),
            note: String::new(),
        }
    }

    #[test]
    fn rejects_impossible_numbers() {
        assert!(validate(120, 80, Some(70)));
        assert!(!validate(80, 120, None));
        assert!(!validate(40, 30, None));
        assert!(!validate(120, 80, Some(10)));
    }

    #[test]
    fn window_includes_today_and_excludes_the_eighth_day() {
        assert!(in_last_days("2026-12-13", "2026-12-13", 7));
        assert!(in_last_days("2026-12-07", "2026-12-13", 7));
        assert!(!in_last_days("2026-12-06", "2026-12-13", 7));
        assert_eq!(shift_days("2026-12-13", -6).as_deref(), Some("2026-12-07"));
    }

    #[test]
    fn average_rounds_and_skips_missing_pulse() {
        let readings = vec![
            reading("2026-12-13", Slot::Morning, 120, 80, Some(60)),
            reading("2026-12-13", Slot::Evening, 130, 90, None),
        ];
        let average = average(&readings).unwrap();
        assert_eq!(average.systolic, 125);
        assert_eq!(average.diastolic, 85);
        assert_eq!(average.pulse, Some(60));
        assert_eq!(average.count, 2);
    }

    #[test]
    fn very_high_wins_over_the_home_target() {
        let very_high = reading("2026-12-13", Slot::Morning, 181, 70, None);
        assert_eq!(status(&very_high, 130, 80), Status::VeryHigh);
        let above = reading("2026-12-13", Slot::Morning, 128, 82, None);
        assert_eq!(status(&above, 130, 80), Status::Above);
        let usual = reading("2026-12-13", Slot::Morning, 118, 76, None);
        assert_eq!(status(&usual, 130, 80), Status::Ok);
    }

    fn book_with(readings: Vec<Reading>) -> Book {
        Book {
            readings,
            ..Book::default()
        }
    }

    #[test]
    fn very_high_alert_beats_other_scenarios() {
        let book = book_with(vec![
            reading("2026-12-13", Slot::Morning, 180, 70, None),
            reading("2026-12-12", Slot::Morning, 160, 100, None),
            reading("2026-12-11", Slot::Morning, 162, 101, None),
        ]);
        assert_eq!(
            current_alert(&book, "2026-12-13"),
            Some(Alert::VeryHigh {
                systolic: 180,
                diastolic: 70
            })
        );
    }

    #[test]
    fn three_high_readings_ask_to_contact_a_doctor() {
        let book = book_with(vec![
            reading("2026-12-13", Slot::Morning, 160, 90, None),
            reading("2026-12-12", Slot::Evening, 150, 100, None),
            reading("2026-12-11", Slot::Night, 161, 95, None),
        ]);
        assert_eq!(
            current_alert(&book, "2026-12-13"),
            Some(Alert::RepeatedHigh { count: 3 })
        );
    }

    #[test]
    fn rising_week_needs_six_readings_in_each_week() {
        let mut readings = Vec::new();
        for day in 8..=13 {
            readings.push(reading(
                &format!("2026-12-{day:02}"),
                Slot::Morning,
                120,
                78,
                None,
            ));
        }
        for day in 1..=5 {
            readings.push(reading(
                &format!("2026-12-{day:02}"),
                Slot::Morning,
                110,
                70,
                None,
            ));
        }
        assert_eq!(
            current_alert(&book_with(readings.clone()), "2026-12-13"),
            None
        );

        readings.push(reading("2026-12-06", Slot::Evening, 110, 70, None));
        assert_eq!(
            current_alert(&book_with(readings), "2026-12-13"),
            Some(Alert::Rising {
                systolic: 10,
                diastolic: 8
            })
        );
    }

    #[test]
    fn average_at_or_above_135_85_is_for_the_next_visit() {
        let book = book_with(vec![
            reading("2026-12-13", Slot::Morning, 136, 80, None),
            reading("2026-12-12", Slot::Morning, 134, 80, None),
        ]);
        assert_eq!(
            current_alert(&book, "2026-12-13"),
            Some(Alert::AverageHigh {
                systolic: 135,
                diastolic: 80
            })
        );
    }

    #[test]
    fn low_reading_is_information() {
        let book = book_with(vec![reading("2026-12-13", Slot::Morning, 88, 58, None)]);
        assert_eq!(
            current_alert(&book, "2026-12-13"),
            Some(Alert::Low {
                systolic: 88,
                diastolic: 58
            })
        );
    }
}
