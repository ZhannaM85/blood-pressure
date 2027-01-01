mod app;
mod backup;
mod chart;
mod charts;
mod clock;
#[cfg(test)]
mod exif;
mod i18n;
mod lcd;
mod model;
mod pdf;
mod photo;
mod release_notes;
mod slot;
mod store;
mod today;
mod update;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
