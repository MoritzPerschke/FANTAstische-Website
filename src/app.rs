use leptos::prelude::*;
use leptos_meta::{provide_meta_context, MetaTags, Stylesheet, Title};
use leptos_router::{
    components::{Redirect, Route, Router, Routes, A},
    path,
};

use crate::api::auth::is_logged_in;
use crate::pages::home::CollectionPage;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone() />
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    use crate::pages::{admin::AdminPage, login::LoginPage};
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    view! {
        // injects a stylesheet into the document <head>
        // id=leptos means cargo-leptos will hot-reload this stylesheet
        <Stylesheet id="leptos" href="/pkg/gabsis_fantastische_website.css"/>

        // sets the document title
        <Title text="Fanta Sammlung"/>

        // content for this welcome page
        <Router>
            <main>
                <Routes fallback=|| view! { <NotFound/> }>
                    <Route path=path!("/") view=|| view! { <Redirect path="/home"/> }/>
                    <Route path=path!("/home") view=HomePage/>
                    <Route path=path!("/login") view=LoginPage/>
                    <Route path=path!("/admin") view=AdminPage/>
                </Routes>
            </main>
        </Router>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    #[cfg(feature = "ssr")]
    if let Some(resp) = use_context::<leptos_axum::ResponseOptions>() {
        resp.set_status(axum::http::StatusCode::NOT_FOUND);
    }

    view! {
        <Title text="Page not found"/>
        <img src="/img/crushed_can.webp" alt="Fanta 404"/>
        <h1>"404"</h1>
        <p>"Nicht so FANTAstisch - Seite nicht gefunden"</p>
        <A href="/">"Back to the home page"</A>
    }
}

/// Renders the home page of your application.
#[component]
fn HomePage() -> impl IntoView {
    use crate::components::admin_login::{AdminLogin, AdminLogout};
    let logged_in = Resource::new(|| (), |_| is_logged_in());

    view! {
        <h1>"Website für Gabsi's Fanta-sammlung"</h1>
        <CollectionPage/>
        <p>"Todo:"</p>
        <div style="display:flex; justify-content: center; width: 70vw; margin:0 auto">
            <ul style="list-style-position: inside;">
                <li>"View die alle DB einträge in grid auflistet"</li>
                <li>"View für einzelne Dosen, links<->rechts swipe zum browsen"</li>
            </ul>
        </div>
        <Suspense fallback=|| ()>
            <p>
                {move || logged_in.get().map(|r| match r {
                    Ok(true) => "Logged in",
                    Ok(false) => "Logged out",
                    Err(_) => "Fuck"
                    })}
            </p>
        </Suspense>
        <div style="display: flex; flex-direction: horizontal; justify-content: center;">
            <AdminLogin/>
            <AdminLogout/>
        </div>
    }
}
