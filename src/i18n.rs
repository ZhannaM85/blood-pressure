use crate::model::{Alert, Slot};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    En,
    Ru,
}

impl Locale {
    pub fn from_setting(value: Option<&str>) -> Option<Self> {
        match value {
            Some("en") => Some(Locale::En),
            Some("ru") => Some(Locale::Ru),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Ru => "ru",
        }
    }

    pub fn html_lang(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Ru => "ru",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Dict {
    pub locale: Locale,
    pub title: &'static str,
    pub view: &'static str,
    pub edit: &'static str,
    pub today: &'static str,
    pub history: &'static str,
    pub charts: &'static str,
    pub export_tab: &'static str,
    pub systolic: &'static str,
    pub diastolic: &'static str,
    pub pulse: &'static str,
    pub time: &'static str,
    pub note: &'static str,
    pub save: &'static str,
    pub close: &'static str,
    pub clear: &'static str,
    pub not_logged: &'static str,
    pub average: &'static str,
    pub no_readings: &'static str,
    pub disclaimer: &'static str,
    pub above: &'static str,
    pub very_high: &'static str,
    pub target: &'static str,
    pub name_on_pdf: &'static str,
    pub days_7: &'static str,
    pub days_14: &'static str,
    pub days_30: &'static str,
    pub days_all: &'static str,
    pub download_pdf: &'static str,
    pub backup: &'static str,
    pub restore: &'static str,
    pub restore_confirm: &'static str,
    pub bad_file: &'static str,
    pub bad_reading: &'static str,
    pub pdf_title: &'static str,
    pub pdf_average: &'static str,
    pub pdf_count: &'static str,
    pub pdf_none: &'static str,
    pub page: &'static str,
    pub note_placeholder: &'static str,
    pub settings: &'static str,
    pub unit: &'static str,
    pub date: &'static str,
    pub slot: &'static str,
    pub release_notes: &'static str,
    pub update_available: &'static str,
    pub reload: &'static str,
    pub reloading: &'static str,
    pub photo: &'static str,
    pub photo_reading: &'static str,
    pub photo_unreadable: &'static str,
    pub photo_implausible: &'static str,
    pub chart_pressure: &'static str,
    pub chart_pulse: &'static str,
    pub alert_urgent: &'static str,
    pub alert_soon: &'static str,
    pub alert_info: &'static str,
    pub alert_very_high: &'static str,
    pub alert_repeated: &'static str,
    pub alert_next_visit: &'static str,
    pub alert_low: &'static str,
}

impl Dict {
    pub fn get(locale: Locale) -> Self {
        match locale {
            Locale::En => EN,
            Locale::Ru => RU,
        }
    }

    pub fn slot(self, slot: Slot) -> &'static str {
        match (self.locale, slot) {
            (Locale::En, Slot::Morning) => "Morning",
            (Locale::En, Slot::Afternoon) => "Afternoon",
            (Locale::En, Slot::Evening) => "Evening",
            (Locale::En, Slot::Night) => "Night",
            (Locale::Ru, Slot::Morning) => "Утро",
            (Locale::Ru, Slot::Afternoon) => "День",
            (Locale::Ru, Slot::Evening) => "Вечер",
            (Locale::Ru, Slot::Night) => "Ночь",
        }
    }

    pub fn progress(self, logged: usize, is_today: bool) -> String {
        match (self.locale, is_today) {
            (Locale::En, true) => format!("{logged} of 4 today"),
            (Locale::En, false) => format!("{logged} of 4"),
            (Locale::Ru, true) => format!("{logged} из 4 сегодня"),
            (Locale::Ru, false) => format!("{logged} из 4"),
        }
    }

    pub fn format_date(self, iso: &str) -> String {
        let mut parts = iso.split('-');
        let Some(year) = parts.next() else {
            return iso.to_string();
        };
        let Some(month) = parts.next().and_then(|month| month.parse::<usize>().ok()) else {
            return iso.to_string();
        };
        let Some(day) = parts.next() else {
            return iso.to_string();
        };
        let months: [&str; 12] = match self.locale {
            Locale::En => [
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ],
            Locale::Ru => [
                "янв", "фев", "мар", "апр", "мая", "июн", "июл", "авг", "сен", "окт", "ноя", "дек",
            ],
        };
        let Some(month_name) = months.get(month.wrapping_sub(1)) else {
            return iso.to_string();
        };
        let day = day.trim_start_matches('0');
        format!("{day} {month_name} {year}")
    }

    pub fn alert_title(self, alert: &Alert) -> &'static str {
        match alert.kind() {
            crate::model::AlertKind::Urgent => self.alert_urgent,
            crate::model::AlertKind::Soon => self.alert_soon,
            crate::model::AlertKind::Info => self.alert_info,
        }
    }

    pub fn alert_reason(self, alert: &Alert) -> String {
        match alert {
            Alert::VeryHigh {
                systolic,
                diastolic,
            } => format!(
                "{} {systolic}/{diastolic}. {}",
                self.alert_very_high,
                self.alert_urgent_help()
            ),
            Alert::RepeatedHigh { count } => format!("{} ({count}).", self.alert_repeated),
            Alert::Rising {
                systolic,
                diastolic,
            } => match self.locale {
                Locale::En => format!("Average up {systolic} / {diastolic} from last week."),
                Locale::Ru => {
                    format!("Среднее выше на {systolic} / {diastolic}, чем на прошлой неделе.")
                }
            },
            Alert::AverageHigh {
                systolic,
                diastolic,
            } => format!("{}: {systolic}/{diastolic}.", self.alert_next_visit),
            Alert::Low {
                systolic,
                diastolic,
            } => format!("{systolic}/{diastolic}. {}", self.alert_low),
        }
    }

    fn alert_urgent_help(self) -> &'static str {
        match self.locale {
            Locale::En => {
                "Rest 5 minutes and measure again. If it stays this high, or you have chest pain, shortness of breath, a severe headache, vision changes, weakness, or trouble speaking, call emergency services."
            }
            Locale::Ru => {
                "Отдохните 5 минут и измерьте снова. Если давление остаётся таким же высоким или есть боль в груди, одышка, сильная головная боль, изменения зрения, слабость или нарушение речи, вызовите скорую."
            }
        }
    }
}

const EN: Dict = Dict {
    locale: Locale::En,
    title: "Blood pressure",
    view: "View",
    edit: "Edit",
    today: "Today",
    history: "History",
    charts: "Charts",
    export_tab: "Export",
    systolic: "Systolic",
    diastolic: "Diastolic",
    pulse: "Pulse",
    time: "Time",
    note: "Note",
    save: "Save",
    close: "Close",
    clear: "Clear",
    not_logged: "Not logged",
    average: "7-day average",
    no_readings: "No readings yet",
    disclaimer: "This is a log for your doctor, not a diagnosis.",
    above: "Above target",
    very_high: "Very high",
    target: "Home target",
    name_on_pdf: "Name on the PDF",
    days_7: "7 days",
    days_14: "14 days",
    days_30: "30 days",
    days_all: "All",
    download_pdf: "Download PDF",
    backup: "Download backup",
    restore: "Restore backup",
    restore_confirm: "Replace every reading on this phone with this backup?",
    bad_file: "This file is not a blood pressure backup.",
    bad_reading: "Check the numbers. Systolic must be higher than diastolic, within a plausible range.",
    pdf_title: "Blood pressure log",
    pdf_average: "Averages",
    pdf_count: "Readings",
    pdf_none: "No readings in this period.",
    page: "Page",
    note_placeholder: "After coffee",
    settings: "Settings",
    unit: "mmHg",
    date: "Date",
    slot: "Time of day",
    release_notes: "Release notes",
    update_available: "A new version is available.",
    reload: "Reload",
    reloading: "Reloading…",
    photo: "Read from a photo",
    photo_reading: "Reading the photo…",
    photo_unreadable: "Could not read the monitor. Try a closer, straight photo of the screen.",
    photo_implausible: "Those numbers do not look like a blood pressure reading. Try another photo.",
    chart_pressure: "Blood pressure",
    chart_pulse: "Pulse",
    alert_urgent: "Contact emergency services if it stays high",
    alert_soon: "Contact a doctor",
    alert_info: "Low reading",
    alert_very_high: "Very high reading",
    alert_repeated: "Three or more readings of 160/100 or above in the last 7 days",
    alert_next_visit: "Seven-day average is at or above 135/85",
    alert_low: "Low readings without symptoms can be normal. Contact a doctor if there is dizziness or fainting.",
};

const RU: Dict = Dict {
    locale: Locale::Ru,
    title: "Давление",
    view: "Просмотр",
    edit: "Правка",
    today: "Сегодня",
    history: "История",
    charts: "Графики",
    export_tab: "Экспорт",
    systolic: "Верхнее",
    diastolic: "Нижнее",
    pulse: "Пульс",
    time: "Время",
    note: "Заметка",
    save: "Сохранить",
    close: "Закрыть",
    clear: "Стереть",
    not_logged: "Нет записи",
    average: "Среднее за 7 дней",
    no_readings: "Пока нет записей",
    disclaimer: "Это дневник для врача, не диагноз.",
    above: "Выше цели",
    very_high: "Очень высокое",
    target: "Домашняя цель",
    name_on_pdf: "Имя в PDF",
    days_7: "7 дней",
    days_14: "14 дней",
    days_30: "30 дней",
    days_all: "Все",
    download_pdf: "Скачать PDF",
    backup: "Скачать копию",
    restore: "Восстановить",
    restore_confirm: "Заменить все записи на этом телефоне этой копией?",
    bad_file: "Этот файл не является копией дневника.",
    bad_reading: "Проверьте числа. Верхнее должно быть больше нижнего и в обычных пределах.",
    pdf_title: "Дневник давления",
    pdf_average: "Средние",
    pdf_count: "Записей",
    pdf_none: "Нет записей за этот период.",
    page: "Стр.",
    note_placeholder: "После кофе",
    settings: "Настройки",
    unit: "мм рт. ст.",
    date: "Дата",
    slot: "Время суток",
    release_notes: "Что нового",
    update_available: "Доступна новая версия.",
    reload: "Обновить",
    reloading: "Обновление…",
    photo: "Считать с фото",
    photo_reading: "Читаю фото…",
    photo_unreadable: "Не удалось прочитать экран. Снимите ближе и ровнее.",
    photo_implausible: "Эти числа не похожи на запись давления. Попробуйте другое фото.",
    chart_pressure: "Давление",
    chart_pulse: "Пульс",
    alert_urgent: "Вызовите скорую, если давление не снижается",
    alert_soon: "Обратитесь к врачу",
    alert_info: "Низкое давление",
    alert_very_high: "Очень высокое значение",
    alert_repeated: "Три или больше значений 160/100 или выше за последние 7 дней",
    alert_next_visit: "Среднее за 7 дней не ниже 135/85",
    alert_low: "Низкие значения без симптомов могут быть обычными. Обратитесь к врачу при головокружении или обмороке.",
};
