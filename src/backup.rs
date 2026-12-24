use leptos::prelude::*;

use crate::i18n::Dict;
use crate::model::Book;
use crate::store;

#[component]
pub fn Backup(book: RwSignal<Book>, dict: Memo<Dict>) -> impl IntoView {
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

pub fn download(filename: &str, mime: &str, bytes: &[u8]) {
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
