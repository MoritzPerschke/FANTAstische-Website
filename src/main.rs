pub fn main() -> anyhow::Result<()> {
    #[cfg(feature = "ssr")]
    tokio::runtime::Runtime::new()
        .expect("failed to start Tokio runtime")
        .block_on(serve())?;

    Ok(())
}

#[cfg(feature = "ssr")]
async fn serve() -> anyhow::Result<()> {
    use axum::Router;
    use gabsis_fantastische_website::app::*;
    use http::{header, HeaderValue};
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer};

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                tracing_subscriber::EnvFilter::new("info,gabsis_fantastische_website=debug")
            }),
        )
        .init();

    dotenvy::dotenv().ok();

    std::fs::create_dir_all("data/images")?;
    let pool = sqlx::SqlitePool::connect("sqlite://data/collection.db?mode=rwc").await?;
    sqlx::migrate!().run(&pool).await?;

    let conf = get_configuration(None)?;
    let addr = conf.leptos_options.site_addr;
    let leptos_options = conf.leptos_options;
    // Generate the list of routes in your Leptos App
    let routes = generate_route_list(App);

    let images: Router<LeptosOptions> = Router::new()
        .fallback_service(ServeDir::new("data/images"))
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=604800"),
        ));

    let app = Router::new()
        .leptos_routes_with_context(
            &leptos_options,
            routes,
            {
                let pool = pool.clone();
                move || provide_context(pool.clone())
            },
            {
                let leptos_options = leptos_options.clone();
                move || shell(leptos_options.clone())
            },
        )
        .nest("/static/images", images)
        .fallback(leptos_axum::file_and_error_handler_with_context(
            {
                let pool = pool.clone();
                move || provide_context(pool.clone())
            },
            shell,
        ))
        .with_state(leptos_options);

    tracing::info!("listening on http://{}", &addr);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app.into_make_service())
        .await?;

    Ok(())
}
