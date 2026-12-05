//! The composition root wires a single local store into the API and SSR application.
use axum::{
    Router,
    http::{StatusCode, header},
    middleware,
    response::Html,
    routing::get,
};
use leptos_config::LeptosOptions;
use std::{path::Path, sync::Arc};
use tower_http::services::ServeDir;

pub use realms_app::Error;
pub use realms_sqlite::Database;

pub fn router(db: Database) -> Router {
    router_with_options(
        db,
        LeptosOptions::builder()
            .output_name("realms")
            .site_root("target/site")
            .build(),
    )
}

pub fn router_with_options(db: Database, options: LeptosOptions) -> Router {
    let service: Arc<dyn realms_app::Service> = Arc::new(db);
    let assets = Path::new(&*options.site_root).join(&*options.site_pkg_dir);
    let browser = realms_web::router(service.clone(), options)
        .layer(middleware::from_fn(realms_http::same_origin_guard));
    realms_http::router(service)
        .merge(browser)
        .nest_service("/pkg", ServeDir::new(assets))
        .route(
            "/realms-mark.svg",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "image/svg+xml")],
                    include_str!("../../assets/realms-mark.svg"),
                )
            }),
        )
        .route(
            "/legacy-export",
            get(|| async { Html(include_str!("../../migration/legacy/index.html")) }),
        )
        .fallback(|| async {
            (
                StatusCode::NOT_FOUND,
                [(header::CONTENT_TYPE, "application/json")],
                r#"{"error":{"code":"not_found","message":"unknown route"}}"#,
            )
        })
        .method_not_allowed_fallback(|| async {
            (
                StatusCode::METHOD_NOT_ALLOWED,
                [(header::CONTENT_TYPE, "application/json")],
                r#"{"error":{"code":"method_not_allowed","message":"unsupported method"}}"#,
            )
        })
}
