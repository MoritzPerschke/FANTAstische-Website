use crate::api::auth::is_logged_in;
use leptos::prelude::*;
use leptos_router::components::Redirect;

/// Shows its children only to a logged-in admin, otherwise redirects to /login.
#[component]
pub fn RequireLogin(children: ChildrenFn) -> impl IntoView {
    // Created fresh every time the page opens, so it's never out of date
    let logged_in = Resource::new(|| (), |_| is_logged_in());

    view! {
        <Suspense fallback=|| view! { <p>"Checking Login"</p> }>
            {move || logged_in.get().map(|result| match result {
                Ok(true) => children().into_any(),
                _ => view! { <Redirect path="/login"/> }.into_any(),
            })}
        </Suspense>
    }
}
