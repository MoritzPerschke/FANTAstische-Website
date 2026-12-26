use leptos::prelude::*;
use crate::{api::public::entries::list_collection, database::entry::DatabaseEntry};


#[component]
pub fn CollectionPage() -> impl IntoView {
    let cans = Resource::new(|| (), |_| list_collection());

    view! {
        <Suspense fallback=|| view! { <p>"Loading..."</p> }>
            {move || cans.get().map(|result| match result {
                Ok(cans) => view! {
                    <div class="can-grid">
                        {cans.into_iter().map(|can| view! { <CanCard can/> }).collect_view()}
                    </div>
                }.into_any(),
                Err(_) => view! { <p class="error">"Could not load collection"</p> }.into_any(),
            })}
        </Suspense>
    }
}

#[component]
fn CanCard(can: DatabaseEntry) -> impl IntoView {
    let src = match &can.image_path {
        Some(file) => format!("/static/images/{file}"),
        None => "/img/placeholder.webp".to_string(),
    };
    let title = can.flavor.clone().unwrap_or_else(|| "Unknown".into());
    let details = [can.origin.as_deref(), can.design.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");

    view! {
        <figure class="can-card">
            <img src=src alt=title.clone() loading="lazy"/>
            <figcaption>
                <strong>{title}</strong>
                <span>{details}</span>
            </figcaption>
        </figure>
    }
}
