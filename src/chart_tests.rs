use super::*;
use crate::i18n::{Dict, Locale};
use crate::model::{Book, Reading, Slot};

fn reading(
    date: &str,
    slot: Slot,
    time: &str,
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
        time: time.into(),
        note: String::new(),
    }
}

fn ticks_for(start: &str, end: &str, locale: Locale) -> Vec<AxisTick> {
    let dict = Dict::get(locale);
    pick_axis_ticks(&day_marks(start, end), |date| dict.format_date(date))
}

fn assert_ticks_do_not_overlap(ticks: &[AxisTick]) {
    for pair in ticks.windows(2) {
        assert!(
            !ticks_overlap(&pair[0], &pair[1]),
            "{} overlaps {}",
            pair[0].date,
            pair[1].date
        );
    }
    for tick in ticks {
        let width = tick_width(&tick.head, &tick.year);
        let (left, right) = tick_bounds(tick, width);
        assert!(left >= 0.0, "{} clips left", tick.date);
        assert!(right <= WIDTH, "{} clips right", tick.date);
    }
}

#[test]
fn same_day_readings_become_one_average_point() {
    let mut book = Book::default();
    book.upsert(reading(
        "2026-12-13",
        Slot::Morning,
        "08:00",
        120,
        80,
        Some(60),
    ));
    book.upsert(reading("2026-12-13", Slot::Evening, "19:00", 130, 90, None));
    let chart = build(&book, "2026-12-13", Some(7)).unwrap();
    assert_eq!(chart.points.len(), 1);
    assert_eq!(chart.points[0].systolic, 125);
    assert_eq!(chart.points[0].diastolic, 85);
    assert_eq!(chart.points[0].pulse, Some(60));
    assert_eq!(chart.points[0].date, "2026-12-13");
}

#[test]
fn each_logged_day_is_one_point_in_every_range() {
    let mut book = Book::default();
    book.upsert(reading(
        "2026-11-20",
        Slot::Morning,
        "08:00",
        118,
        76,
        Some(68),
    ));
    book.upsert(reading(
        "2026-12-12",
        Slot::Morning,
        "08:00",
        120,
        80,
        Some(70),
    ));
    book.upsert(reading(
        "2026-12-12",
        Slot::Night,
        "22:00",
        124,
        82,
        Some(72),
    ));
    book.upsert(reading(
        "2026-12-13",
        Slot::Afternoon,
        "13:00",
        122,
        81,
        Some(71),
    ));

    let week = build(&book, "2026-12-13", Some(7)).unwrap();
    assert_eq!(week.points.len(), 2);
    assert_eq!(week.points[0].systolic, 122);
    assert_eq!(week.start, "2026-12-07");
    assert_eq!(week.end, "2026-12-13");

    let fortnight = build(&book, "2026-12-13", Some(14)).unwrap();
    assert_eq!(fortnight.points.len(), 2);

    let month = build(&book, "2026-12-13", Some(30)).unwrap();
    assert_eq!(month.points.len(), 3);

    let all = build(&book, "2026-12-13", None).unwrap();
    assert_eq!(all.points.len(), 3);
    assert_eq!(all.start, "2026-11-20");
    assert_eq!(all.end, "2026-12-13");
}

#[test]
fn a_missing_day_breaks_the_line() {
    let mut book = Book::default();
    book.upsert(reading(
        "2026-12-11",
        Slot::Morning,
        "08:00",
        120,
        80,
        Some(70),
    ));
    book.upsert(reading(
        "2026-12-13",
        Slot::Morning,
        "08:00",
        122,
        81,
        Some(70),
    ));
    let chart = build(&book, "2026-12-13", Some(7)).unwrap();
    assert_eq!(chart.points.len(), 2);
    assert_eq!(chart.sys_segments.len(), 2);
    assert!(chart.sys_segments.iter().all(|path| !path.contains('L')));
}

#[test]
fn axis_ticks_use_shared_dates_and_do_not_overlap() {
    for locale in [Locale::En, Locale::Ru] {
        let week = ticks_for("2026-12-19", "2026-12-25", locale);
        assert!(week.len() >= 4);
        assert_eq!(week.first().unwrap().date, "2026-12-19");
        assert_eq!(week.last().unwrap().date, "2026-12-25");
        assert_ticks_do_not_overlap(&week);
        let dict = Dict::get(locale);
        for tick in &week {
            let formatted = dict.format_date(&tick.date);
            assert!(formatted.starts_with(&tick.head));
            assert!(formatted.ends_with(&tick.year));
        }

        let fortnight = ticks_for("2026-12-12", "2026-12-25", locale);
        assert_ticks_do_not_overlap(&fortnight);

        let month = ticks_for("2026-11-26", "2026-12-25", locale);
        assert!(month.len() < 30);
        assert_ticks_do_not_overlap(&month);

        let all = ticks_for("2026-10-01", "2026-12-25", locale);
        assert!(all.len() < 20);
        assert_ticks_do_not_overlap(&all);
    }
}

#[test]
fn y_ticks_cover_more_than_min_and_max() {
    let pressure = y_tick_values(42, 140);
    assert!(pressure.len() >= 5 && pressure.len() <= 7);
    assert_eq!(pressure.first().copied(), Some(42));
    assert_eq!(pressure.last().copied(), Some(140));

    let pulse = y_tick_values(65, 97);
    assert!(pulse.len() >= 5 && pulse.len() <= 7);
    assert_eq!(pulse.first().copied(), Some(65));
    assert_eq!(pulse.last().copied(), Some(97));

    let ticks = scale_ticks(42, 140);
    assert_eq!(ticks.len(), pressure.len());
    assert!(ticks.windows(2).all(|pair| pair[0].y > pair[1].y));

    let crowded = y_tick_values(70, 141);
    assert_eq!(crowded.first().copied(), Some(70));
    assert_eq!(crowded.last().copied(), Some(141));
    assert!(!crowded.contains(&140), "{crowded:?}");
}
