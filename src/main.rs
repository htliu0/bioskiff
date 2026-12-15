mod app;
mod catalog;
mod components;
mod core;
mod i18n;
mod modules;

fn main() {
    let document = web_sys::window()
        .expect("window is unavailable")
        .document()
        .expect("document is unavailable");
    let root = document
        .get_element_by_id("app")
        .expect("the #app root element is missing");
    yew::Renderer::<app::App>::with_root(root).render();
}
