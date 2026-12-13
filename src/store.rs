use crate::model::{Book, Reading, validate};

const KEY: &str = "bp-log-v1";

pub fn load() -> Book {
    let Some(storage) = local_storage() else {
        return Book::default();
    };
    let Ok(Some(raw)) = storage.get_item(KEY) else {
        return Book::default();
    };
    parse_backup(&raw).unwrap_or_default()
}

pub fn save(book: &Book) {
    let Some(storage) = local_storage() else {
        return;
    };
    if let Ok(raw) = serde_json::to_string(book) {
        let _ = storage.set_item(KEY, &raw);
    }
}

pub fn parse_backup(raw: &str) -> Option<Book> {
    let book: Book = serde_json::from_str(raw).ok()?;
    if book.version != 1 {
        return None;
    }
    if book.readings.iter().any(|reading| !reading_ok(reading)) {
        return None;
    }
    let mut book = book;
    if !(70..=250).contains(&book.settings.target_systolic) {
        book.settings.target_systolic = 130;
    }
    if !(40..=150).contains(&book.settings.target_diastolic) {
        book.settings.target_diastolic = 80;
    }
    book.settings.export_name.truncate(80);
    Some(book)
}

fn reading_ok(reading: &Reading) -> bool {
    validate(reading.systolic, reading.diastolic, reading.pulse)
        && reading.note.chars().count() <= 200
        && is_date(&reading.date)
        && is_time(&reading.time)
}

fn is_date(value: &str) -> bool {
    let mut parts = value.split('-');
    let year = parts.next().and_then(|part| part.parse::<i32>().ok());
    let month = parts.next().and_then(|part| part.parse::<u32>().ok());
    let day = parts.next().and_then(|part| part.parse::<u32>().ok());
    parts.next().is_none()
        && year.is_some_and(|year| (1900..=2500).contains(&year))
        && month.is_some_and(|month| (1..=12).contains(&month))
        && day.is_some_and(|day| (1..=31).contains(&day))
}

fn is_time(value: &str) -> bool {
    let mut parts = value.split(':');
    let hour = parts.next().and_then(|part| part.parse::<u32>().ok());
    let minute = parts.next().and_then(|part| part.parse::<u32>().ok());
    parts.next().is_none()
        && hour.is_some_and(|hour| hour < 24)
        && minute.is_some_and(|minute| minute < 60)
        && value.len() == 5
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}
