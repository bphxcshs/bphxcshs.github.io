mod app;
mod assets;
mod components;
mod model;

fn main() {
    leptos::mount::mount_to_body(app::App);
}
