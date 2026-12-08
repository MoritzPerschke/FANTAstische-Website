use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{FormData, HtmlFormElement};

use crate::api::admin::upload::upload_csv;

#[component]
pub fn CsvUpload() -> impl IntoView {
    let upload = Action::new_local(|data: &FormData| upload_csv(data.clone().into()));

    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let form: HtmlFormElement = ev.target().unwrap().unchecked_into();
        let data = FormData::new_with_form(&form).unwrap();
        upload.dispatch_local(data);
    };

    view! {
        <div style="border:1px solid red">
            <h2>"CSV File upload component:"</h2>
            <form on:submit=on_submit>
                <input type="file" name="file" accept=".csv,text/csv" required/>
                <button type="submit" disabled=move || upload.pending().get()>"Upload file"</button>
            </form>
                {move || upload.value().get().map(|result| match result {
                    Ok(n) => view! {<p>{format!("Imported {n} entries")}</p>}.into_any(),
                    Err(e) => view! {<p class="error">{e.to_string()}</p>}.into_any(),
                })}
        </div>
    }
}
