//! Detect a newer GitHub Pages deploy via `version.json` (same idea as my-money).

use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

const CHECK_INTERVAL_MS: i32 = 60_000;

/// Commit SHA baked at build time on Pages; `"dev"` for local builds.
pub fn app_version() -> &'static str {
    option_env!("APP_VERSION").unwrap_or("dev")
}

fn version_json_url() -> Option<String> {
    let window = web_sys::window()?;
    let href = window.location().href().ok()?;
    let base = if href.ends_with('/') {
        href
    } else if let Some(index) = href.rfind('/') {
        format!("{}/", &href[..=index])
    } else {
        format!("{href}/")
    };
    Some(format!(
        "{base}version.json?t={}",
        js_sys::Date::now() as u64
    ))
}

async fn remote_version() -> Option<String> {
    let url = version_json_url()?;
    let window = web_sys::window()?;
    let init = web_sys::RequestInit::new();
    init.set_cache(web_sys::RequestCache::NoStore);
    let request = web_sys::Request::new_with_str_and_init(&url, &init).ok()?;
    let response = wasm_bindgen_futures::JsFuture::from(window.fetch_with_request(&request))
        .await
        .ok()?
        .dyn_into::<web_sys::Response>()
        .ok()?;
    if !response.ok() {
        return None;
    }
    let text = wasm_bindgen_futures::JsFuture::from(response.text().ok()?)
        .await
        .ok()?
        .as_string()?;
    let parsed: serde_json::Value = serde_json::from_str(&text).ok()?;
    parsed
        .get("version")
        .and_then(|value| value.as_str())
        .map(str::to_string)
}

async fn check_for_update(available: RwSignal<bool>) {
    if let Some(document) = web_sys::window().and_then(|window| window.document())
        && document.hidden()
    {
        return;
    }
    let Some(remote) = remote_version().await else {
        return;
    };
    if remote != app_version() {
        available.set(true);
    }
}

pub async fn reload_for_update() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let container = window.navigator().service_worker();
    if let Ok(regs) = wasm_bindgen_futures::JsFuture::from(container.get_registrations()).await
        && let Ok(list) = regs.dyn_into::<js_sys::Array>()
    {
        for value in list.iter() {
            if let Ok(reg) = value.dyn_into::<web_sys::ServiceWorkerRegistration>()
                && let Ok(promise) = reg.unregister()
            {
                let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
            }
        }
    }
    if let Ok(caches) = window.caches()
        && let Ok(keys) = wasm_bindgen_futures::JsFuture::from(caches.keys()).await
        && let Ok(list) = keys.dyn_into::<js_sys::Array>()
    {
        for key in list.iter() {
            if let Some(name) = key.as_string() {
                let _ = wasm_bindgen_futures::JsFuture::from(caches.delete(&name)).await;
            }
        }
    }
    let _ = window.location().reload();
}

/// Polls `version.json` once a minute and when the tab becomes visible.
pub fn watch_for_updates(available: RwSignal<bool>) {
    spawn_local(async move {
        check_for_update(available).await;
    });

    if let Some(window) = web_sys::window() {
        let tick = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
            let available = available;
            spawn_local(async move {
                check_for_update(available).await;
            });
        }) as Box<dyn FnMut()>);
        let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
            tick.as_ref().unchecked_ref(),
            CHECK_INTERVAL_MS,
        );
        tick.forget();

        if let Some(document) = window.document() {
            let on_vis = wasm_bindgen::closure::Closure::wrap(Box::new(move || {
                let available = available;
                spawn_local(async move {
                    check_for_update(available).await;
                });
            }) as Box<dyn FnMut()>);
            let _ = document.add_event_listener_with_callback(
                "visibilitychange",
                on_vis.as_ref().unchecked_ref(),
            );
            on_vis.forget();
        }
    }
}
