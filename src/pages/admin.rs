use leptos::prelude::*;

use crate::{
    api::auth::is_logged_in,
    components::{admin_login::AdminLogout, require_login::RequireLogin},
};

#[component]
pub fn AdminPage() -> impl IntoView {
    let admin = Resource::new(|| (), async |_| is_logged_in().await.unwrap());
    view! {
        <RequireLogin>
        <Show
            when=move || admin.get().unwrap_or(false)
            fallback=|| view! { <p>"Login form goes here"</p> }
        >
            <AdminPanel/>
            <AdminLogout/>
        </Show>
        </RequireLogin>
    }
}

#[component]
fn AdminPanel() -> impl IntoView {
    view! {
        <h1>"This should be inaccessible without proper auth"</h1>
    }
}
