use leptos::prelude::*;

use crate::api::auth::is_admin;

#[component]
pub fn AdminPage() -> impl IntoView {
    let admin = Resource::new(|| (), async |_| is_admin().await.unwrap());
    view! {
        <Suspense fallback=|| view! { <p>"Checking login..."</p> }>
        <Show 
            when=move || admin.get().unwrap_or(false)
            fallback=|| view! { <p>"Login form goes here"</p> }
        >
            <AdminPanel/>
        </Show>
        </Suspense>
    }
}

#[component]
fn AdminPanel() -> impl IntoView {
    view! {
        <h1>"This should be inaccessible without proper auth"</h1>
    }
}
