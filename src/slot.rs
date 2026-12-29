use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::clock::now_hhmm;
use crate::i18n::Dict;
use crate::lcd::ReadError;
use crate::model::{Book, Reading, Slot, Status, status, validate};
use crate::photo;
use crate::store;

#[component]
pub fn ReadingCard(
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
    let reading_photo = RwSignal::new(false);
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
        if dirty.get() {
            return;
        }
        let message = error.get();
        if message.is_empty() || reading_photo.get() {
            return;
        }
        let dict = dict.get();
        if message != dict.photo_unreadable && message != dict.photo_implausible {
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
    let photo_id = StoredValue::new(id("photo"));
    let row_date = StoredValue::new(date);

    let on_photo = move |event: web_sys::Event| {
        let Some(input) = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
        else {
            return;
        };
        let Some(file) = input.files().and_then(|files| files.get(0)) else {
            return;
        };
        input.set_value("");
        reading_photo.set(true);
        editing.set(true);
        error.set(dict.get().photo_reading.to_string());
        spawn_local(async move {
            match photo::read_file(file).await {
                Ok(reading) => {
                    sys.set(reading.systolic.to_string());
                    dia.set(reading.diastolic.to_string());
                    pulse.set(reading.pulse.to_string());
                    if time.get_untracked().trim().is_empty() {
                        time.set(now_hhmm());
                    }
                    error.set(String::new());
                }
                Err(ReadError::Unreadable) => {
                    sys.set(String::new());
                    dia.set(String::new());
                    pulse.set(String::new());
                    error.set(dict.get_untracked().photo_unreadable.to_string());
                }
                Err(ReadError::Implausible) => {
                    sys.set(String::new());
                    dia.set(String::new());
                    pulse.set(String::new());
                    error.set(dict.get_untracked().photo_implausible.to_string());
                }
            }
            reading_photo.set(false);
        });
    };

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
                            <label
                                class="icon-btn"
                                class:busy=move || reading_photo.get()
                                aria-label=move || dict.get().photo
                                aria-busy=move || reading_photo.get().to_string()
                            >
                                <input
                                    id=photo_id.get_value()
                                    class="photo-file"
                                    type="file"
                                    accept="image/*"
                                    prop:disabled=move || reading_photo.get()
                                    on:change=on_photo
                                />
                                <svg class="glyph" viewBox="0 0 24 24" aria-hidden="true">
                                    <path d="M4 8h3l1.5-2h7L17 8h3a1 1 0 0 1 1 1v9a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1z" />
                                    <circle cx="12" cy="13" r="3.2" />
                                </svg>
                            </label>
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
            </Show>
            <p class="error">{move || error.get()}</p>
        </article>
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
