use crate::{
    Database,
    domain::*,
    error::{Error, Result},
    store::{self, Resource},
};
use axum::{
    Json, Router,
    extract::{
        DefaultBodyLimit, FromRequest, Path, Query, Request, State, rejection::QueryRejection,
    },
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::de::DeserializeOwned;
use serde_json::{Value as Body, json};

fn failure(status: StatusCode, code: &str, message: &str) -> Response {
    (
        status,
        Json(json!({"error":{"code":code,"message":message}})),
    )
        .into_response()
}
impl IntoResponse for Error {
    fn into_response(self) -> Response {
        let (status, code) = match self {
            Self::Invalid(_) => (StatusCode::UNPROCESSABLE_ENTITY, "invalid"),
            Self::Conflict(_) => (StatusCode::CONFLICT, "conflict"),
            Self::Missing(_) => (StatusCode::NOT_FOUND, "not_found"),
            Self::Busy => (StatusCode::SERVICE_UNAVAILABLE, "busy"),
            Self::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        };
        failure(status, code, &self.to_string())
    }
}
struct Input<T>(T);
impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for Input<T> {
    type Rejection = Response;
    async fn from_request(req: Request, state: &S) -> std::result::Result<Self, Response> {
        Json::<T>::from_request(req, state)
            .await
            .map(|Json(x)| Self(x))
            .map_err(|err| failure(err.status(), "invalid_body", &err.body_text()))
    }
}
pub fn router(db: Database) -> Router {
    Router::new()
        .route("/healthz", get(health))
        .route("/v1/entities", post(create_entity))
        .route("/v1/entities/{id}", get(get_entity))
        .route("/v1/evidence", post(create_evidence))
        .route("/v1/evidence/{id}", get(get_evidence))
        .route("/v1/assertions", post(create_assertion))
        .route("/v1/assertions/{id}", get(get_assertion))
        .route("/v1/monographs", post(create_monograph))
        .route("/v1/monographs/{id}", get(get_monograph))
        .route("/v1/monographs/{book}/editions", post(publish))
        .route("/v1/monographs/{book}/editions/{edition}", get(edition))
        .route(
            "/v1/monographs/{book}/editions/{edition}/atlas/{entity}",
            get(atlas),
        )
        .fallback(|| async { failure(StatusCode::NOT_FOUND, "not_found", "unknown route") })
        .method_not_allowed_fallback(|| async {
            failure(
                StatusCode::METHOD_NOT_ALLOWED,
                "method_not_allowed",
                "unsupported method",
            )
        })
        .layer(DefaultBodyLimit::max(2 * 1024 * 1024))
        .with_state(db)
}
async fn health(State(db): State<Database>) -> Result<Json<Body>> {
    db.run(|conn| {
        conn.query_row("SELECT 1", [], |_| Ok(()))?;
        Ok(())
    })
    .await?;
    Ok(Json(json!({"status":"ok"})))
}
async fn create_entity(
    State(db): State<Database>,
    Input(input): Input<Entity>,
) -> Result<(StatusCode, Json<Body>)> {
    let value = db.run(move |conn| store::entity(conn, input)).await?;
    Ok((StatusCode::CREATED, Json(value)))
}
async fn get_entity(State(db): State<Database>, Path(id): Path<String>) -> Result<Json<Body>> {
    get_resource(db, Resource::Entity, id).await
}
async fn create_evidence(
    State(db): State<Database>,
    Input(input): Input<Evidence>,
) -> Result<(StatusCode, Json<Body>)> {
    let value = db.run(move |conn| store::evidence(conn, input)).await?;
    Ok((StatusCode::CREATED, Json(value)))
}
async fn get_evidence(State(db): State<Database>, Path(id): Path<String>) -> Result<Json<Body>> {
    get_resource(db, Resource::Evidence, id).await
}
async fn create_assertion(
    State(db): State<Database>,
    Input(input): Input<Assertion>,
) -> Result<(StatusCode, Json<Body>)> {
    let value = db.run(move |conn| store::assertion(conn, input)).await?;
    Ok((StatusCode::CREATED, Json(value)))
}
async fn get_assertion(State(db): State<Database>, Path(id): Path<String>) -> Result<Json<Body>> {
    get_resource(db, Resource::Assertion, id).await
}
async fn create_monograph(
    State(db): State<Database>,
    Input(input): Input<Monograph>,
) -> Result<(StatusCode, Json<Body>)> {
    let value = db.run(move |conn| store::monograph(conn, input)).await?;
    Ok((StatusCode::CREATED, Json(value)))
}
async fn get_monograph(State(db): State<Database>, Path(id): Path<String>) -> Result<Json<Body>> {
    get_resource(db, Resource::Monograph, id).await
}
async fn get_resource(db: Database, resource: Resource, id: String) -> Result<Json<Body>> {
    db.run(move |conn| {
        let tx = conn.transaction()?;
        let result = store::read(&tx, resource, &id)?;
        tx.commit()?;
        Ok(Json(result))
    })
    .await
}
async fn publish(
    State(db): State<Database>,
    Path(book): Path<String>,
    Input(input): Input<Publish>,
) -> Result<(StatusCode, Json<Body>)> {
    let (new, result) = db
        .run(move |conn| store::publish(conn, &book, input))
        .await?;
    Ok((
        if new {
            StatusCode::CREATED
        } else {
            StatusCode::OK
        },
        Json(result),
    ))
}
async fn edition(
    State(db): State<Database>,
    Path((book, key)): Path<(String, String)>,
) -> Result<Json<Body>> {
    db.run(move |conn| store::edition(conn, &book, &key))
        .await
        .map(Json)
}
async fn atlas(
    State(db): State<Database>,
    Path((book, key, entity)): Path<(String, String, String)>,
    page: std::result::Result<Query<Page>, QueryRejection>,
) -> Response {
    let page = match page {
        Ok(Query(p)) => p,
        Err(e) => return failure(e.status(), "invalid_query", &e.body_text()),
    };
    db.run(move |conn| store::atlas(conn, &book, &key, &entity, page))
        .await
        .map(Json)
        .into_response()
}
