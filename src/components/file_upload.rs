use gloo_file::{futures::read_as_text, File};
use web_sys::{Event, HtmlInputElement};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct FileUploadProps {
    pub accept: AttrValue,
    pub label: AttrValue,
    pub on_loaded: Callback<String>,
}

#[function_component(FileUpload)]
pub fn file_upload(props: &FileUploadProps) -> Html {
    let on_loaded = props.on_loaded.clone();
    let on_change = Callback::from(move |event: Event| {
        let input: HtmlInputElement = event.target_unchecked_into();
        let Some(file) = input.files().and_then(|files| files.get(0)) else {
            return;
        };
        input.set_value("");
        let file = File::from(file);
        let on_loaded = on_loaded.clone();
        wasm_bindgen_futures::spawn_local(async move {
            if let Ok(contents) = read_as_text(&file).await {
                on_loaded.emit(contents);
            }
        });
    });

    html! {
        <label class="upload-button">
            <input type="file" accept={props.accept.clone()} onchange={on_change}/>
            {props.label.clone()}
        </label>
    }
}
