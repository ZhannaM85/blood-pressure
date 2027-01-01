//! User-facing changelog, most-recent-first. Add a row when an issue ships.

#[derive(Clone, Copy)]
pub struct ReleaseNote {
    /// Incrementing counter, oldest entry = 1. Never reused or renumbered.
    pub version: u32,
    #[allow(dead_code)]
    pub issue: u32,
    /// Civil date (`YYYY-MM-DD`) for the shared formatter.
    pub date: &'static str,
    pub en: &'static str,
    pub ru: &'static str,
}

impl ReleaseNote {
    pub fn text(self, locale: crate::i18n::Locale) -> &'static str {
        match locale {
            crate::i18n::Locale::En => self.en,
            crate::i18n::Locale::Ru => self.ru,
        }
    }
}

pub fn latest_version() -> Option<u32> {
    RELEASE_NOTES.first().map(|note| note.version)
}

pub const RELEASE_NOTES: &[ReleaseNote] = &[
    ReleaseNote {
        version: 29,
        issue: 31,
        date: "2027-01-01",
        en: "A photo of the UA-780 screen is more likely to fill systolic, diastolic, and pulse. Check the numbers, then save.",
        ru: "Фото экрана UA-780 чаще заполняет верхнее, нижнее и пульс. Проверьте числа и сохраните.",
    },
    ReleaseNote {
        version: 28,
        issue: 32,
        date: "2027-01-01",
        en: "After the first successful open, the log starts from a saved copy on the phone, even if the network is slow or a file is missing.",
        ru: "После первого удачного открытия дневник запускается из сохранённой копии на телефоне, даже если сеть медленная или файл не найден.",
    },
    ReleaseNote {
        version: 27,
        issue: 37,
        date: "2026-12-29",
        en: "Charts draw a dashed grid so a point is easier to read against the scales.",
        ru: "На «Графиках» пунктирная сетка помогает читать точку по шкалам.",
    },
    ReleaseNote {
        version: 26,
        issue: 34,
        date: "2026-12-29",
        en: "Charts show more numbers on both scales. The left axis is blood pressure; the right axis is pulse.",
        ru: "На «Графиках» больше делений на обеих шкалах. Слева давление, справа пульс.",
    },
    ReleaseNote {
        version: 25,
        issue: 33,
        date: "2026-12-29",
        en: "The camera sits on the edit screen. View cards keep only the pencil.",
        ru: "Камера теперь на экране правки. На карточках просмотра остаётся только карандаш.",
    },
    ReleaseNote {
        version: 24,
        issue: 36,
        date: "2026-12-26",
        en: "Charts plot one average per day. The x-axis shows the dates, and a tap shows that day's averages.",
        ru: "На «Графиках» одна средняя точка за день. На оси дат указаны дни, нажатие показывает средние за день.",
    },
    ReleaseNote {
        version: 23,
        issue: 26,
        date: "2026-12-23",
        en: "Charts shows systolic, diastolic, and pulse on one screen. Tap a point for the reading.",
        ru: "На «Графиках» верхнее, нижнее и пульс на одном экране. Нажмите точку, чтобы увидеть запись.",
    },
    ReleaseNote {
        version: 22,
        issue: 25,
        date: "2026-12-23",
        en: "Today shows one alert when readings suggest contacting a doctor. The PDF includes the same alert.",
        ru: "На «Сегодня» появляется одно предупреждение, если по записям стоит обратиться к врачу. То же предупреждение есть в PDF.",
    },
    ReleaseNote {
        version: 21,
        issue: 24,
        date: "2026-12-24",
        en: "On Today, a camera button fills a slot from a photo of the A&D UA-780 screen. Check the numbers, then save.",
        ru: "На «Сегодня» кнопка камеры заполняет слот по фото экрана A&D UA-780. Проверьте числа и сохраните.",
    },
    ReleaseNote {
        version: 20,
        issue: 30,
        date: "2026-12-23",
        en: "If the app does not start, Copy logs puts a startup report on the clipboard.",
        ru: "Если приложение не запускается, «Скопировать журнал» копирует отчёт о запуске.",
    },
    ReleaseNote {
        version: 19,
        issue: 28,
        date: "2026-12-23",
        en: "If the app does not start, the page says so and offers Reload instead of staying blank.",
        ru: "Если приложение не запускается, страница сообщает об этом и предлагает «Обновить», а не остаётся пустой.",
    },
    ReleaseNote {
        version: 18,
        issue: 27,
        date: "2026-12-23",
        en: "Typing in a field no longer zooms the page on iPhone.",
        ru: "При вводе в поле страница на iPhone больше не увеличивается.",
    },
    ReleaseNote {
        version: 17,
        issue: 29,
        date: "2026-12-23",
        en: "Edit mode on a slot has a Close button that leaves without saving.",
        ru: "В режиме правки слота есть кнопка «Закрыть»: можно выйти без сохранения.",
    },
    ReleaseNote {
        version: 16,
        issue: 21,
        date: "2026-12-17",
        en: "When a new version is deployed, a banner offers Reload so a home-screen copy is not stuck on an old build.",
        ru: "Когда выходит новая версия, баннер предлагает «Обновить», чтобы копия на домашнем экране не оставалась на старой сборке.",
    },
    ReleaseNote {
        version: 15,
        issue: 20,
        date: "2026-12-17",
        en: "Export shows a short changelog and the current version, so you can see which build you are on.",
        ru: "В Экспорте есть короткий журнал изменений и номер версии — видно, какая сборка установлена.",
    },
    ReleaseNote {
        version: 14,
        issue: 23,
        date: "2026-12-17",
        en: "On Today, tap the date between the arrows to open a calendar and jump to any past day.",
        ru: "На «Сегодня» нажмите дату между стрелками — откроется календарь, можно сразу выбрать прошедший день.",
    },
    ReleaseNote {
        version: 13,
        issue: 22,
        date: "2026-12-17",
        en: "The Time value sits vertically centered in its field, like Systolic, Diastolic, and Pulse.",
        ru: "Значение времени выровнено по вертикали в поле, как верхнее, нижнее и пульс.",
    },
    ReleaseNote {
        version: 12,
        issue: 19,
        date: "2026-12-16",
        en: "Save on a slot stays muted until something in the fields changes.",
        ru: "«Сохранить» на слоте приглушена, пока в полях ничего не изменилось.",
    },
    ReleaseNote {
        version: 11,
        issue: 18,
        date: "2026-12-16",
        en: "Pencil, save, and trash icons are monochrome and match each other.",
        ru: "Иконки карандаша, сохранения и корзины одноцветные и согласованы.",
    },
    ReleaseNote {
        version: 10,
        issue: 17,
        date: "2026-12-16",
        en: "The next-day control on Today shows an arrow, not raw code, and stays off when the day is today.",
        ru: "Кнопка следующего дня на «Сегодня» показывает стрелку, а не код, и выключена, если открыт сегодняшний день.",
    },
    ReleaseNote {
        version: 9,
        issue: 16,
        date: "2026-12-15",
        en: "Today is one page: edit, save, and clear each slot without a separate View and Edit mode.",
        ru: "«Сегодня» — одна страница: правка, сохранение и очистка каждого слота без отдельных режимов просмотра и правки.",
    },
    ReleaseNote {
        version: 8,
        issue: 15,
        date: "2026-12-15",
        en: "The Time field matches the size of Systolic, Diastolic, and Pulse.",
        ru: "Поле времени совпадает по размеру с верхним, нижним и пульсом.",
    },
    ReleaseNote {
        version: 7,
        issue: 13,
        date: "2026-12-15",
        en: "Step back through past days on Today to add or fix a reading. Future days stay blocked.",
        ru: "На «Сегодня» можно листать назад по дням и добавить или поправить запись. Будущие дни недоступны.",
    },
    ReleaseNote {
        version: 6,
        issue: 12,
        date: "2026-12-15",
        en: "PDF export has an All choice beside 7, 14, and 30 days.",
        ru: "В экспорте PDF есть вариант «Все» рядом с 7, 14 и 30 днями.",
    },
    ReleaseNote {
        version: 5,
        issue: 14,
        date: "2026-12-13",
        en: "The phone shows the log instead of a blank page after install.",
        ru: "На телефоне после установки открывается дневник, а не пустая страница.",
    },
    ReleaseNote {
        version: 4,
        issue: 9,
        date: "2026-12-13",
        en: "Download and restore a JSON backup. Readings stay on the phone.",
        ru: "Можно скачать и восстановить JSON-копию. Записи остаются на телефоне.",
    },
    ReleaseNote {
        version: 3,
        issue: 8,
        date: "2026-12-13",
        en: "Download a PDF log in English or Russian for your doctor.",
        ru: "Можно скачать PDF-дневник на английском или русском для врача.",
    },
    ReleaseNote {
        version: 2,
        issue: 6,
        date: "2026-12-13",
        en: "History lists days newest first, with empty slots shown as a dash.",
        ru: "История показывает дни от новых к старым; пустые слоты — прочерк.",
    },
    ReleaseNote {
        version: 1,
        issue: 5,
        date: "2026-12-13",
        en: "Log morning, afternoon, evening, and night readings on the phone.",
        ru: "На телефоне можно записывать утро, день, вечер и ночь.",
    },
];
