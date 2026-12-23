use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::chart;
use crate::i18n::{Dict, Locale};
use crate::model::{
    AlertKind, Book, Reading, SLOTS, Slot, Status, average, current_alert, status, validate,
};
use crate::release_notes::{self, RELEASE_NOTES};
use crate::store;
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
fn Today(book: RwSignal<Book>, selected_date: RwSignal<String>, dict: Memo<Dict>) -> impl IntoView {
    let today_for_average = today_iso();
    let shift = move |delta: i32| {
        let today = today_iso();
        let current = selected_date.get();
        let Some(next) = crate::model::shift_days(&current, delta) else {
            return;
        };
        if next <= today {
            selected_date.set(next);
        }
    };
    // A `>` inside a view! attribute ends the tag, and the rest of the
    // button is painted as text. Keep the comparison out of the markup.
    let next_disabled = move || selected_date.get() >= today_iso();

    let pick_date = move |event: web_sys::Event| {
        let value = event_target_value(&event);
        let today = today_iso();
        if !value.is_empty() && value <= today {
            selected_date.set(value);
        }
    };

    view! {
        <div class="day-nav">
            <button
                type="button"
                aria-label="Previous day"
                on:click=move |_| shift(-1)
            >
                "‹"
            </button>
            <label class="day-label">
                <span aria-hidden="true">
                    {move || dict.get().format_date(&selected_date.get())}
                </span>
                <input
                    type="date"
                    aria-label="Choose date"
                    prop:value=move || selected_date.get()
                    prop:max=today_iso
                    on:change=pick_date
                />
            </label>
            <button
                type="button"
                aria-label="Next day"
                prop:disabled=next_disabled
                on:click=move |_| shift(1)
            >
                "›"
            </button>
        </div>
        {move || {
            current_alert(&book.get(), &today_iso()).map(|alert| {
                let dict = dict.get();
                let kind = match alert.kind() {
                    AlertKind::Urgent => "urgent",
                    AlertKind::Soon => "soon",
                    AlertKind::Info => "info",
                };
                view! {
                    <section class=format!("alert-zone {kind}") role="status">
                        <p class="alert-title">{dict.alert_title(&alert)}</p>
                        <p class="alert-reason">{dict.alert_reason(&alert)}</p>
                    </section>
                }
            })
        }}
        <p class="average">
            {move || {
                let dict = dict.get();
                let readings = book.get().in_window(&today_for_average, 7);
                match average(&readings) {
                    Some(summary) => {
                        let pulse = summary
                            .pulse
                            .map(|pulse| pulse.to_string())
                            .unwrap_or_else(|| "–".into());
                        format!(
                            "{} {}/{} · {} {}",
                            dict.average, summary.systolic, summary.diastolic, dict.pulse, pulse
                        )
                    }
                    None => dict.no_readings.to_string(),
                }
            }}
        </p>
        {move || {
            let date = selected_date.get();
            SLOTS
                .into_iter()
                .map(|slot| {
                    view! {
                        <ReadingCard
                            book
                            date=date.clone()
                            period=slot
                            can_edit=true
                            dict
                        />
                    }
                })
                .collect_view()
        }}
    }
}

#[component]
fn History(book: RwSignal<Book>, dict: Memo<Dict>) -> impl IntoView {
    let dates = Memo::new(move |_| book.get().dates_desc());
    view! {
        <Show
            when=move || dates.get().is_empty()
            fallback=move || {
                dates
                    .get()
                    .into_iter()
                    .map(|date| {
                        let heading = date.clone();
                        view! {
                            <section class="day">
                                <h2>{move || dict.get().format_date(&heading)}</h2>
                                {SLOTS
                                    .into_iter()
                                    .map(|slot| {
                                        view! {
                                            <ReadingCard
                                                book
                                                date=date.clone()
                                                period=slot
                                                can_edit=false
                                                dict
                                            />
                                        }
                                    })
                                    .collect_view()}
                            </section>
                        }
                    })
                    .collect_view()
            }
        >
            <p class="empty">{move || dict.get().no_readings}</p>
        </Show>
    }
}

#[component]
fn Charts(book: RwSignal<Book>, dict: Memo<Dict>) -> impl IntoView {
    let range = RwSignal::new(Some(7u16));
    let active = RwSignal::new(None::<usize>);
    let model = Memo::new(move |_| chart::build(&book.get(), &today_iso(), range.get()));
    Effect::new(move |_| {
        let _ = range.get();
        active.set(None);
    });
    let close_tooltip = window_event_listener(leptos::ev::click, move |_| active.set(None));
    on_cleanup(move || close_tooltip.remove());

    view! {
        <section class="chart-panel">
            <div class="choices" role="group">
                <button
                    type="button"
                    aria-pressed=move || (range.get() == Some(7)).to_string()
                    on:click=move |event| {
                        event.stop_propagation();
                        range.set(Some(7));
                    }
                >
                    {move || dict.get().days_7}
                </button>
                <button
                    type="button"
                    aria-pressed=move || (range.get() == Some(14)).to_string()
                    on:click=move |event| {
                        event.stop_propagation();
                        range.set(Some(14));
                    }
                >
                    {move || dict.get().days_14}
                </button>
                <button
                    type="button"
                    aria-pressed=move || (range.get() == Some(30)).to_string()
                    on:click=move |event| {
                        event.stop_propagation();
                        range.set(Some(30));
                    }
                >
                    {move || dict.get().days_30}
                </button>
                <button
                    type="button"
                    aria-pressed=move || range.get().is_none().to_string()
                    on:click=move |event| {
                        event.stop_propagation();
                        range.set(None);
                    }
                >
                    {move || dict.get().days_all}
                </button>
            </div>
            {move || match model.get() {
                None => view! { <p class="empty">{dict.get().no_readings}</p> }.into_any(),
                Some(chart) => {
                    let target_sys = chart.target_sys_y;
                    let target_dia = chart.target_dia_y;
                    let sys_segments = chart.sys_segments.clone();
                    let dia_segments = chart.dia_segments.clone();
                    let pulse_segments = chart.pulse_segments.clone();
                    let points = chart.points.clone();
                    let point_count = points.len();
                    let axis_start = chart.start.clone();
                    let axis_end = chart.end.clone();
                    let pressure_min = chart.pressure_min.to_string();
                    let pressure_max = chart.pressure_max.to_string();
                    let pulse_min = chart.pulse_min.to_string();
                    let pulse_max = chart.pulse_max.to_string();
                    view! {
                        <div class="chart-legend">
                            <span class="sys">{move || dict.get().systolic}</span>
                            <span class="dia">{move || dict.get().diastolic}</span>
                            <span class="pulse">{move || dict.get().pulse}</span>
                        </div>
                        <div class="chart-wrap">
                            <svg class="chart-svg" viewBox="0 0 320 210" role="img">
                                <text class="chart-tick pressure" x="28" y="14" text-anchor="end">{pressure_max}</text>
                                <text class="chart-tick pressure" x="28" y="178" text-anchor="end">{pressure_min}</text>
                                <text class="chart-tick pulse" x="296" y="14">{pulse_max}</text>
                                <text class="chart-tick pulse" x="296" y="178">{pulse_min}</text>
                                <line class="chart-target" x1="32" x2="292" y1=target_sys y2=target_sys />
                                <line class="chart-target" x1="32" x2="292" y1=target_dia y2=target_dia />
                                {sys_segments.into_iter().map(|d| view! { <path class="chart-line sys" d=d /> }).collect_view()}
                                {dia_segments.into_iter().map(|d| view! { <path class="chart-line dia" d=d /> }).collect_view()}
                                {pulse_segments.into_iter().map(|d| view! { <path class="chart-line pulse" d=d /> }).collect_view()}
                                {points.clone().into_iter().map(|point| {
                                    let x = point.x;
                                    let sys_y = point.sys_y;
                                    view! { <circle class="chart-dot sys" cx=x cy=sys_y r="3.5" /> }
                                }).collect_view()}
                                {points.clone().into_iter().map(|point| {
                                    let x = point.x;
                                    let dia_y = point.dia_y;
                                    view! { <circle class="chart-dot dia" cx=x cy=dia_y r="3.5" /> }
                                }).collect_view()}
                                {points.clone().into_iter().filter_map(|point| {
                                    let pulse_y = point.pulse_y?;
                                    let x = point.x;
                                    Some(view! { <circle class="chart-dot pulse" cx=x cy=pulse_y r="3.5" /> })
                                }).collect_view()}
                                {points.into_iter().enumerate().map(|(index, point)| {
                                    let sys_y = point.sys_y;
                                    let x = point.x;
                                    view! {
                                        <circle
                                            class="chart-point"
                                            cx=x
                                            cy=sys_y
                                            r="10"
                                            on:click=move |event| {
                                                event.stop_propagation();
                                                active.set(Some(index));
                                            }
                                            on:pointerenter=move |_| active.set(Some(index))
                                        />
                                    }
                                }).collect_view()}
                            </svg>
                            {move || {
                                let index = active.get()?;
                                let chart = model.get()?;
                                let point = chart.points.get(index)?;
                                let (left, top) = chart::tooltip_origin(point.x, point.sys_y);
                                let dict = dict.get();
                                let pulse = point.reading.pulse.map(|pulse| pulse.to_string()).unwrap_or_else(|| "–".into());
                                Some(view! {
                                    <div
                                        class="chart-tooltip"
                                        style=format!(
                                            "left:{:.1}%;top:{:.1}%",
                                            left / chart::WIDTH * 100.0,
                                            top / chart::HEIGHT * 100.0
                                        )
                                        on:click=move |event| event.stop_propagation()
                                        on:pointerdown=move |event| event.stop_propagation()
                                        on:pointermove=move |event| event.stop_propagation()
                                    >
                                        <p>{dict.format_date(&point.reading.date)}</p>
                                        <p>{dict.slot(point.reading.slot)}</p>
                                        <p>{format!("{} / {}", point.reading.systolic, point.reading.diastolic)}</p>
                                        <p>{format!("{} {}", dict.pulse, pulse)}</p>
                                    </div>
                                })
                            }}
                        </div>
                        <p class="chart-axis">
                            {move || {
                                let dict = dict.get();
                                format!("{} – {}", dict.format_date(&axis_start), dict.format_date(&axis_end))
                            }}
                        </p>
                        <span class="sr-only">{point_count}</span>
                    }.into_any()
                }
            }}
        </section>
    }
}

#[component]
fn ReadingCard(
    book: RwSignal<Book>,
    date: String,
    period: Slot,
    can_edit: bool,
    dict: Memo<Dict>,
) -> impl IntoView {
    let date_key = date.clone();
    let stored = Memo::new(move |_| book.get().reading(&date_key, period).cloned());
    let editing = RwSignal::new(false);
    let (sys_value, dia_value, pulse_value, time_value, note_value) =
        saved_fields(&stored.get_untracked());
    let sys = RwSignal::new(sys_value);
    let dia = RwSignal::new(dia_value);
    let pulse = RwSignal::new(pulse_value);
    let time = RwSignal::new(time_value);
    let note = RwSignal::new(note_value);
    let error = RwSignal::new(String::new());
    Effect::new(move |_| {
        let (sys_value, dia_value, pulse_value, time_value, note_value) =
            saved_fields(&stored.get());
        sys.set(sys_value);
        dia.set(dia_value);
        pulse.set(pulse_value);
        time.set(time_value);
        note.set(note_value);
        error.set(String::new());
    });
    let dirty = Memo::new(move |_| {
        let (sys_value, dia_value, pulse_value, time_value, note_value) =
            saved_fields(&stored.get());
        sys.get() != sys_value
            || dia.get() != dia_value
            || pulse.get() != pulse_value
            || time.get() != time_value
            || note.get() != note_value
    });
    Effect::new(move |_| {
        if !dirty.get() && !error.get().is_empty() {
            error.set(String::new());
        }
    });

    let date_for_id = date.clone();
    let id = move |kind: &str| format!("{kind}-{date_for_id}-{}", period.as_str());
    let sys_id = id("sys");
    let dia_id = id("dia");
    let pulse_id = id("pulse");
    let time_id = id("time");
    let note_id = id("note");
    let row_date = StoredValue::new(date);

    view! {
        <article class="card slot">
            <div class="slot-head">
                <h2>{move || dict.get().slot(period)}</h2>
                <Show when=move || can_edit>
                    <div class="icon-actions">
                        <Show when=move || !editing.get()>
                            <button
                                class="icon-btn"
                                type="button"
                                aria-label=move || dict.get().edit
                                on:click=move |_| editing.set(true)
                            >
                                <svg class="glyph" viewBox="0 0 24 24" aria-hidden="true">
                                    <path d="M12 20h9" />
                                    <path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z" />
                                </svg>
                            </button>
                        </Show>
                        <Show when=move || editing.get()>
                            <button
                                class="icon-btn"
                                class:primary=move || dirty.get()
                                type="button"
                                aria-label=move || dict.get().save
                                prop:disabled=move || !dirty.get()
                                on:click=move |_| {
                                    if !dirty.get() {
                                        return;
                                    }
                                    if save_reading(
                                        book, dict, error, row_date, period, sys, dia, pulse, time, note,
                                    ) {
                                        editing.set(false);
                                    }
                                }
                            >
                                <svg class="glyph" viewBox="0 0 24 24" aria-hidden="true">
                                    <path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2z" />
                                    <path d="M17 21v-8H7v8" />
                                    <path d="M7 3v5h8" />
                                </svg>
                            </button>
                            <button
                                class="icon-btn"
                                type="button"
                                aria-label=move || dict.get().close
                                on:click=move |_| {
                                    discard_draft(stored, sys, dia, pulse, time, note, error);
                                    editing.set(false);
                                }
                            >
                                <svg class="glyph" viewBox="0 0 24 24" aria-hidden="true">
                                    <path d="M18 6 6 18" />
                                    <path d="m6 6 12 12" />
                                </svg>
                            </button>
                            <Show when=move || stored.get().is_some()>
                                <button
                                    class="icon-btn danger"
                                    type="button"
                                    aria-label=move || dict.get().clear
                                    on:click=move |_| {
                                        clear_reading(book, row_date, period, error);
                                        editing.set(false);
                                    }
                                >
                                    <svg class="glyph" viewBox="0 0 24 24" aria-hidden="true">
                                        <path d="M3 6h18" />
                                        <path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
                                        <path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6" />
                                        <path d="M10 11v6" />
                                        <path d="M14 11v6" />
                                    </svg>
                                </button>
                            </Show>
                        </Show>
                    </div>
                </Show>
            </div>
            <Show when=move || !editing.get() && stored.get().is_some()>
                <p class=move || tone_class(stored.get().as_ref(), &book.get())>
                    {move || stored.get().map(|reading| reading.systolic.to_string()).unwrap_or_default()}
                    "/"
                    {move || stored.get().map(|reading| reading.diastolic.to_string()).unwrap_or_default()}
                </p>
                <p class="meta">
                    {move || stored.get().and_then(|reading| reading.pulse.map(|pulse| pulse.to_string())).unwrap_or_else(|| "–".into())}
                    " · "
                    {move || stored.get().map(|reading| reading.time).unwrap_or_default()}
                </p>
                <p class=move || format!("flag {}", tone_name(stored.get().as_ref(), &book.get()))>
                    {move || tone_label(dict.get(), stored.get().as_ref(), &book.get())}
                </p>
                <p class="note">{move || stored.get().map(|reading| reading.note).unwrap_or_default()}</p>
            </Show>
            <Show when=move || !editing.get() && stored.get().is_none()>
                <p class="empty">{move || dict.get().not_logged}</p>
            </Show>
            <Show when=move || editing.get()>
                <div class="fields">
                    <label for=sys_id.clone()>
                        {move || dict.get().systolic}
                        <input
                            id=sys_id.clone()
                            type="text"
                            inputmode="numeric"
                            prop:value=move || sys.get()
                            on:input=move |event| sys.set(event_target_value(&event))
                        />
                    </label>
                    <label for=dia_id.clone()>
                        {move || dict.get().diastolic}
                        <input
                            id=dia_id.clone()
                            type="text"
                            inputmode="numeric"
                            prop:value=move || dia.get()
                            on:input=move |event| dia.set(event_target_value(&event))
                        />
                    </label>
                    <label for=pulse_id.clone()>
                        {move || dict.get().pulse}
                        <input
                            id=pulse_id.clone()
                            type="text"
                            inputmode="numeric"
                            prop:value=move || pulse.get()
                            on:input=move |event| pulse.set(event_target_value(&event))
                        />
                    </label>
                    <label for=time_id.clone()>
                        {move || dict.get().time}
                        <span class="time-shell">
                            <input
                                id=time_id.clone()
                                type="time"
                                prop:value=move || time.get()
                                on:input=move |event| time.set(event_target_value(&event))
                            />
                        </span>
                    </label>
                    <label class="wide" for=note_id.clone()>
                        {move || dict.get().note}
                        <input
                            id=note_id.clone()
                            type="text"
                            maxlength="200"
                            placeholder=move || dict.get().note_placeholder
                            prop:value=move || note.get()
                            on:input=move |event| note.set(event_target_value(&event))
                        />
                    </label>
                </div>
                <p class="error">{move || error.get()}</p>
            </Show>
        </article>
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

fn tone_name(reading: Option<&Reading>, book: &Book) -> &'static str {
    match reading.map(|reading| {
        status(
            reading,
            book.settings.target_systolic,
            book.settings.target_diastolic,
        )
    }) {
        Some(Status::VeryHigh) => "alert",
        Some(Status::Above) => "above",
        Some(Status::Ok) => "ok",
        None => "",
    }
}

fn tone_class(reading: Option<&Reading>, book: &Book) -> String {
    format!("nums {}", tone_name(reading, book))
}

fn tone_label(dict: Dict, reading: Option<&Reading>, book: &Book) -> &'static str {
    match reading.map(|reading| {
        status(
            reading,
            book.settings.target_systolic,
            book.settings.target_diastolic,
        )
    }) {
        Some(Status::VeryHigh) => dict.very_high,
        Some(Status::Above) => dict.above,
        _ => "",
    }
}

#[allow(clippy::too_many_arguments)]
fn save_reading(
    book: RwSignal<Book>,
    dict: Memo<Dict>,
    error: RwSignal<String>,
    date: StoredValue<String>,
    slot: Slot,
    sys: RwSignal<String>,
    dia: RwSignal<String>,
    pulse: RwSignal<String>,
    time: RwSignal<String>,
    note: RwSignal<String>,
) -> bool {
    let Some(systolic) = sys.get().trim().parse::<u16>().ok() else {
        error.set(dict.get().bad_reading.to_string());
        return false;
    };
    let Some(diastolic) = dia.get().trim().parse::<u16>().ok() else {
        error.set(dict.get().bad_reading.to_string());
        return false;
    };
    let pulse_value = match pulse.get().trim() {
        "" => None,
        text => match text.parse::<u16>() {
            Ok(value) => Some(value),
            Err(_) => {
                error.set(dict.get().bad_reading.to_string());
                return false;
            }
        },
    };
    if !validate(systolic, diastolic, pulse_value) {
        error.set(dict.get().bad_reading.to_string());
        return false;
    }
    let entered = time.get();
    let clock = if entered.len() >= 5 {
        entered.chars().take(5).collect()
    } else {
        now_hhmm()
    };
    let written: String = note.get().trim().chars().take(200).collect();
    book.update(|book| {
        book.upsert(Reading {
            date: date.get_value(),
            slot,
            systolic,
            diastolic,
            pulse: pulse_value,
            time: clock,
            note: written,
        });
    });
    store::save(&book.get());
    error.set(String::new());
    true
}

fn clear_reading(
    book: RwSignal<Book>,
    date: StoredValue<String>,
    slot: Slot,
    error: RwSignal<String>,
) {
    book.update(|book| book.clear(&date.get_value(), slot));
    store::save(&book.get());
    error.set(String::new());
}

fn field(reading: &Option<Reading>, pick: impl Fn(&Reading) -> String) -> String {
    reading.as_ref().map(pick).unwrap_or_default()
}

fn discard_draft(
    stored: Memo<Option<Reading>>,
    sys: RwSignal<String>,
    dia: RwSignal<String>,
    pulse: RwSignal<String>,
    time: RwSignal<String>,
    note: RwSignal<String>,
    error: RwSignal<String>,
) {
    let (sys_value, dia_value, pulse_value, time_value, note_value) = saved_fields(&stored.get());
    sys.set(sys_value);
    dia.set(dia_value);
    pulse.set(pulse_value);
    time.set(time_value);
    note.set(note_value);
    error.set(String::new());
}

fn saved_fields(reading: &Option<Reading>) -> (String, String, String, String, String) {
    (
        field(reading, |reading| reading.systolic.to_string()),
        field(reading, |reading| reading.diastolic.to_string()),
        field(reading, |reading| {
            reading
                .pulse
                .map(|pulse| pulse.to_string())
                .unwrap_or_default()
        }),
        field(reading, |reading| reading.time.clone()),
        field(reading, |reading| reading.note.clone()),
    )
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

fn now_hhmm() -> String {
    let date = js_sys::Date::new_0();
    format!("{:02}:{:02}", date.get_hours(), date.get_minutes())
}

#[component]
fn Backup(book: RwSignal<Book>, dict: Memo<Dict>) -> impl IntoView {
    let message = RwSignal::new(String::new());
    view! {
        <section class="stack">
            <button type="button" on:click=move |_| download_backup(&book.get())>
                {move || dict.get().backup}
            </button>
            <label class="file">
                {move || dict.get().restore}
                <input
                    type="file"
                    accept="application/json,.json"
                    on:change=move |event| restore_backup(event, book, dict, message)
                />
            </label>
            <p class="error">{move || message.get()}</p>
        </section>
    }
}

fn download_backup(book: &Book) {
    let Ok(raw) = serde_json::to_vec_pretty(book) else {
        return;
    };
    download("blood-pressure-backup.json", "application/json", &raw);
}

fn restore_backup(
    event: web_sys::Event,
    book: RwSignal<Book>,
    dict: Memo<Dict>,
    message: RwSignal<String>,
) {
    use wasm_bindgen::JsCast;
    let Some(input) = event
        .target()
        .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
    else {
        return;
    };
    let Some(file) = input.files().and_then(|files| files.get(0)) else {
        return;
    };
    let reader = match web_sys::FileReader::new() {
        Ok(reader) => reader,
        Err(_) => return,
    };
    let reader_for_load = reader.clone();
    let onload = wasm_bindgen::closure::Closure::once(move |_: web_sys::Event| {
        let text = reader_for_load
            .result()
            .ok()
            .and_then(|value| value.as_string())
            .unwrap_or_default();
        let confirmed = web_sys::window()
            .and_then(|window| window.confirm_with_message(dict.get().restore_confirm).ok())
            .unwrap_or(false);
        if !confirmed {
            return;
        }
        match store::parse_backup(&text) {
            Some(restored) => {
                book.set(restored.clone());
                store::save(&restored);
                message.set(String::new());
            }
            None => message.set(dict.get().bad_file.to_string()),
        }
    });
    reader.set_onload(Some(onload.as_ref().unchecked_ref()));
    onload.forget();
    let _ = reader.read_as_text(&file);
    input.set_value("");
}

fn download(filename: &str, mime: &str, bytes: &[u8]) {
    use wasm_bindgen::JsCast;
    let array = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::new();
    parts.push(&array);
    let options = web_sys::BlobPropertyBag::new();
    options.set_type(mime);
    let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &options) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Ok(anchor) = document.create_element("a") else {
        return;
    };
    let Ok(anchor) = anchor.dyn_into::<web_sys::HtmlAnchorElement>() else {
        return;
    };
    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();
    let _ = web_sys::Url::revoke_object_url(&url);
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

fn today_iso() -> String {
    let date = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        date.get_full_year() as i32,
        date.get_month() + 1,
        date.get_date()
    )
}
