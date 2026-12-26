use leptos::prelude::*;
use leptos::server::ServerAction;

use crate::api::auth::{Login, Logout};

#[component]
pub fn AdminLogin() -> impl IntoView {
    let login = ServerAction::<Login>::new();

    view! {
        <ActionForm action=login>
            <input type="password" name="password" class="login" required/>
            <button type="submit" class="login" disabled=move || login.pending().get()>
                {move || if login.pending().get() { "Checking..." } else { "Log in" }}
            </button>
        </ActionForm>
        {move || {
            matches!(login.value().get(), Some(Err(_)))
                .then(|| view! { <p style="color: red">"Falsches Passwort"</p> })
        }}
    }
}

#[component]
pub fn AdminLogout() -> impl IntoView {
    let logout = ServerAction::<Logout>::new();
    view! {
        <ActionForm action=logout>
            <button type="submit" class="logout">"Log out"</button>
        </ActionForm>
    }
}
