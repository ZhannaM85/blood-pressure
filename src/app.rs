use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::backup::{Backup, download};
use crate::charts::Charts;
use crate::clock::today_iso;
use crate::i18n::{Dict, Locale};
use crate::model::{Book, Reading, SLOTS, current_alert};
use crate::release_notes::{self, RELEASE_NOTES};
use crate::store;
use crate::today::{History, Today};
use crate::update;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Today,
    History,
    Charts,
    Export,
}

#[component]
pub fn App() -> impl IntoView {
    let book = RwSignal::new(store::load());
    let panel = RwSignal::new(Panel::Today);
    let selected_date = RwSignal::new(today_iso());
    let locale = Memo::new(move |_| {
        Locale::from_setting(book.get().settings.locale.as_deref()).unwrap_or_else(detect_locale)
    });
    let dict = Memo::new(move |_| Dict::get(locale.get()));

    Effect::new(move |_| {
        let dict = dict.get();
        if let Some(document) = web_sys::window().and_then(|window| window.document()) {
            document.set_title(dict.title);
            if let Some(root) = document.document_element() {
                let _ = root.set_attribute("lang", dict.locale.html_lang());
            }
        }
    });

    let set_locale = move |next: Locale| {
        book.update(|book| book.settings.locale = Some(next.as_str().to_string()));
        store::save(&book.get());
    };

    let update_available = RwSignal::new(false);
    let update_watch_started = StoredValue::new(false);
    Effect::new(move |_| {
        if update_watch_started.get_value() {
            return;
        }
        update_watch_started.set_value(true);
        update::watch_for_updates(update_available);
    });

    view! {
        <main class="app">
            <UpdateBanner available=update_available dict />
            <header class="top">
                <h1>{move || dict.get().title}</h1>
                <div class="switch" role="group">
                    <button
                        type="button"
                        aria-pressed=move || (locale.get() == Locale::En).to_string()
                        on:click=move |_| set_locale(Locale::En)
                    >
                        "EN"
                    </button>
                    <button
                        type="button"
                        aria-pressed=move || (locale.get() == Locale::Ru).to_string()
                        on:click=move |_| set_locale(Locale::Ru)
                    >
                        "RU"
                    </button>
                </div>
            </header>
            <div class="sub">
                <span>{move || dict.get().format_date(&selected_date.get())}</span>
                <span>{move || {
                    let day = selected_date.get();
                    let today = today_iso();
                    dict.get().progress(logged_on(&book.get(), &day), day == today)
                }}</span>
            </div>
            <p class="disclaimer">{move || dict.get().disclaimer}</p>
            <nav class="tabs">
                <button
                    type="button"
                    aria-pressed=move || (panel.get() == Panel::Today).to_string()
                    on:click=move |_| panel.set(Panel::Today)
                >
                    {move || dict.get().today}
                </button>
                <button
                    type="button"
                    aria-pressed=move || (panel.get() == Panel::History).to_string()
                    on:click=move |_| panel.set(Panel::History)
                >
                    {move || dict.get().history}
                </button>
                <button
                    type="button"
                    aria-pressed=move || (panel.get() == Panel::Charts).to_string()
                    on:click=move |_| panel.set(Panel::Charts)
                >
                    {move || dict.get().charts}
                </button>
                <button
                    type="button"
                    aria-pressed=move || (panel.get() == Panel::Export).to_string()
                    on:click=move |_| panel.set(Panel::Export)
                >
                    {move || dict.get().export_tab}
                </button>
            </nav>
            <Show when=move || panel.get() == Panel::Today>
                <Today book selected_date dict />
            </Show>
            <Show when=move || panel.get() == Panel::History>
                <History book dict />
            </Show>
            <Show when=move || panel.get() == Panel::Charts>
                <Charts book dict />
            </Show>
            <Show when=move || panel.get() == Panel::Export>
                <PdfDownload book dict />
                <HomeTarget book dict />
                <Backup book dict />
                <ReleaseNotes dict />
            </Show>
        </main>
    }
}

#[component]
fn UpdateBanner(available: RwSignal<bool>, dict: Memo<Dict>) -> impl IntoView {
    let reloading = RwSignal::new(false);
    view! {
        <Show when=move || available.get()>
            <div class="update-banner" role="status">
                <span>{move || dict.get().update_available}</span>
                <Show
                    when=move || !reloading.get()
                    fallback=move || {
                        view! { <span class="muted">{move || dict.get().reloading}</span> }
                    }
                >
                    <button
                        type="button"
                        class="update-reload"
                        on:click=move |_| {
                            reloading.set(true);
                            spawn_local(async {
                                update::reload_for_update().await;
                            });
                        }
                    >
                        {move || dict.get().reload}
                    </button>
                </Show>
            </div>
        </Show>
    }
}

#[component]
fn ReleaseNotes(dict: Memo<Dict>) -> impl IntoView {
    let version = release_notes::latest_version();
    view! {
        <section class="stack" id="release-notes">
            <h2 class="release-heading">
                <span>{move || dict.get().release_notes}</span>
                {version.map(|version| {
                    view! {
                        <a class="version-badge" href="#release-notes">
                            {format!("v{version}")}
                        </a>
                    }
                })}
            </h2>
            <ul class="release-notes">
                {RELEASE_NOTES
                    .iter()
                    .copied()
                    .map(|note| {
                        view! {
                            <li>
                                <span class="release-meta">
                                    {move || {
                                        format!(
                                            "v{} · {}",
                                            note.version,
                                            dict.get().format_date(note.date)
                                        )
                                    }}
                                </span>
                                <span class="release-text">
                                    {move || note.text(dict.get().locale)}
                                </span>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </section>
    }
}

#[component]
fn PdfDownload(book: RwSignal<Book>, dict: Memo<Dict>) -> impl IntoView {
    let range = RwSignal::new(Some(7u16));
    let name = RwSignal::new(book.get_untracked().settings.export_name);
    let stored_name = Memo::new(move |_| book.get().settings.export_name.clone());
    Effect::new(move |_| name.set(stored_name.get()));
    let save_name = move |_| {
        let value: String = name.get().trim().chars().take(80).collect();
        book.update(|book| book.settings.export_name = value);
        store::save(&book.get());
    };

    view! {
        <section class="stack">
            <div class="choices" role="group">
                <button
                    type="button"
                    aria-pressed=move || (range.get() == Some(7)).to_string()
                    on:click=move |_| range.set(Some(7))
                >
                    {move || dict.get().days_7}
                </button>
                <button
                    type="button"
                    aria-pressed=move || (range.get() == Some(14)).to_string()
                    on:click=move |_| range.set(Some(14))
                >
                    {move || dict.get().days_14}
                </button>
                <button
                    type="button"
                    aria-pressed=move || (range.get() == Some(30)).to_string()
                    on:click=move |_| range.set(Some(30))
                >
                    {move || dict.get().days_30}
                </button>
                <button
                    type="button"
                    aria-pressed=move || range.get().is_none().to_string()
                    on:click=move |_| range.set(None)
                >
                    {move || dict.get().days_all}
                </button>
            </div>
            <label>
                {move || dict.get().name_on_pdf}
                <input
                    type="text"
                    maxlength="80"
                    prop:value=move || name.get()
                    on:input=move |event| name.set(event_target_value(&event))
                    on:change=save_name
                />
            </label>
            <button class="primary" type="button" on:click=move |_| download_pdf(book, dict, range)>
                {move || dict.get().download_pdf}
            </button>
        </section>
    }
}

#[component]
fn HomeTarget(book: RwSignal<Book>, dict: Memo<Dict>) -> impl IntoView {
    let target_sys = RwSignal::new(book.get_untracked().settings.target_systolic.to_string());
    let target_dia = RwSignal::new(book.get_untracked().settings.target_diastolic.to_string());
    let stored_target = Memo::new(move |_| {
        let settings = book.get().settings;
        (settings.target_systolic, settings.target_diastolic)
    });
    Effect::new(move |_| {
        let (sys, dia) = stored_target.get();
        target_sys.set(sys.to_string());
        target_dia.set(dia.to_string());
    });
    let message = RwSignal::new(String::new());
    let save_target = move |_| {
        let sys = target_sys.get().trim().parse::<u16>().ok();
        let dia = target_dia.get().trim().parse::<u16>().ok();
        let (Some(sys), Some(dia)) = (sys, dia) else {
            message.set(dict.get().bad_reading.to_string());
            return;
        };
        if !(70..=250).contains(&sys) || !(40..=150).contains(&dia) || sys <= dia {
            message.set(dict.get().bad_reading.to_string());
            return;
        }
        message.set(String::new());
        book.update(|book| {
            book.settings.target_systolic = sys;
            book.settings.target_diastolic = dia;
        });
        store::save(&book.get());
    };

    view! {
        <section class="stack">
            <h2>{move || dict.get().settings}</h2>
            <label>
                {move || format!("{} · {}", dict.get().target, dict.get().unit)}
                <span class="fields">
                    <input
                        type="text"
                        inputmode="numeric"
                        aria-label=move || dict.get().systolic
                        prop:value=move || target_sys.get()
                        on:input=move |event| target_sys.set(event_target_value(&event))
                        on:change=save_target
                    />
                    <input
                        type="text"
                        inputmode="numeric"
                        aria-label=move || dict.get().diastolic
                        prop:value=move || target_dia.get()
                        on:input=move |event| target_dia.set(event_target_value(&event))
                        on:change=save_target
                    />
                </span>
            </label>
            <p class="error">{move || message.get()}</p>
        </section>
    }
}

fn logged_on(book: &Book, date: &str) -> usize {
    SLOTS
        .iter()
        .filter(|slot| book.reading(date, **slot).is_some())
        .count()
}

fn detect_locale() -> Locale {
    let russian = web_sys::window()
        .and_then(|window| window.navigator().language())
        .is_some_and(|language| language.to_lowercase().starts_with("ru"));
    if russian { Locale::Ru } else { Locale::En }
}

fn download_pdf(book: RwSignal<Book>, dict: Memo<Dict>, range: RwSignal<Option<u16>>) {
    let dict = dict.get();
    let today = today_iso();
    let current = book.get();
    let alert = current_alert(&current, &today).map(|alert| {
        format!(
            "{} — {}",
            dict.alert_title(&alert),
            dict.alert_reason(&alert)
        )
    });
    let (readings, start, end) = match range.get() {
        Some(days) => {
            let readings = current.in_window(&today, days);
            let start = crate::model::shift_days(&today, 1 - i32::from(days))
                .unwrap_or_else(|| today.clone());
            (readings, start, today)
        }
        None => {
            let readings = current.all_sorted();
            let (start, end) = date_span(&readings, &today);
            (readings, start, end)
        }
    };
    let bytes = crate::pdf::render(
        dict,
        &current.settings.export_name,
        &start,
        &end,
        &readings,
        alert.as_deref(),
    );
    download(
        &format!("blood-pressure-{start}-to-{end}.pdf"),
        "application/pdf",
        &bytes,
    );
}

fn date_span(readings: &[Reading], fallback: &str) -> (String, String) {
    if readings.is_empty() {
        return (fallback.to_string(), fallback.to_string());
    }
    let mut dates: Vec<&str> = readings
        .iter()
        .map(|reading| reading.date.as_str())
        .collect();
    dates.sort_unstable();
    (
        dates.first().unwrap().to_string(),
        dates.last().unwrap().to_string(),
    )
}
