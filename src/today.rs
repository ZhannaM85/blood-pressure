use leptos::prelude::*;

use crate::clock::today_iso;
use crate::i18n::Dict;
use crate::model::{AlertKind, Book, SLOTS, average, current_alert};
use crate::slot::ReadingCard;

#[component]
pub fn Today(
    book: RwSignal<Book>,
    selected_date: RwSignal<String>,
    dict: Memo<Dict>,
) -> impl IntoView {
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
pub fn History(book: RwSignal<Book>, dict: Memo<Dict>) -> impl IntoView {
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
