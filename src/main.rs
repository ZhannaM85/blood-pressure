mod model;
mod store;

use leptos::prelude::*;

#[component]
fn App() -> impl IntoView {
    let _book = store::load();
    view! {
        <main class="app">
            <h1>"Blood pressure"</h1>
        </main>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
