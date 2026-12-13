use leptos::prelude::*;

use crate::i18n::{Dict, Locale};
use crate::store;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Today,
    History,
    Export,
}

#[component]
pub fn App() -> impl IntoView {
    let book = RwSignal::new(store::load());
    let editing = RwSignal::new(false);
    let panel = RwSignal::new(Panel::Today);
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

    view! {
        <main class="app">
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
            <p class="sub">{move || dict.get().format_date(&today_iso())}</p>
            <div class="switch" role="group">
                <button
                    type="button"
                    aria-pressed=move || (!editing.get()).to_string()
                    on:click=move |_| editing.set(false)
                >
                    {move || dict.get().view}
                </button>
                <button
                    type="button"
                    aria-pressed=move || editing.get().to_string()
                    on:click=move |_| editing.set(true)
                >
                    {move || dict.get().edit}
                </button>
            </div>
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
                    aria-pressed=move || (panel.get() == Panel::Export).to_string()
                    on:click=move |_| panel.set(Panel::Export)
                >
                    {move || dict.get().export_tab}
                </button>
            </nav>
            <Show when=move || panel.get() == Panel::Today>
                <p class="empty">{move || dict.get().today}</p>
            </Show>
            <Show when=move || panel.get() == Panel::History>
                <p class="empty">{move || dict.get().history}</p>
            </Show>
            <Show when=move || panel.get() == Panel::Export>
                <p class="empty">{move || dict.get().export_tab}</p>
            </Show>
        </main>
    }
}

fn detect_locale() -> Locale {
    let russian = web_sys::window()
        .and_then(|window| window.navigator().language())
        .is_some_and(|language| language.to_lowercase().starts_with("ru"));
    if russian { Locale::Ru } else { Locale::En }
}

fn today_iso() -> String {
    let date = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        date.get_full_year() as i32,
        date.get_month() as u32 + 1,
        date.get_date() as u32
    )
}
