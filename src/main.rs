mod app;
mod chart;
mod i18n;
mod model;
mod pdf;
mod release_notes;
mod store;
mod update;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
