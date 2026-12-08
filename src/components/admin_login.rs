use leptos::prelude::*;
use leptos::server::ServerAction;

use crate::api::auth::Login;

#[component]
pub fn AdminLogin() -> impl IntoView {
        let login = ServerAction::<Login>::new();
    view! {
        <ActionForm action=login>
            <input type="password" name="password" required/>
            <button type="submit">"Log in"</button>
        </ActionForm>
    }
}
