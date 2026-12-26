use leptos::prelude::*;

use crate::components::admin_login::AdminLogin;

#[component]
pub fn LoginPage() -> impl IntoView {
    // maybe the login page needs some more later, so i added this wrapper component
    view! {
        <AdminLogin/>
    }
}
