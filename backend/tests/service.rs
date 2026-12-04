use axum::{
    Router,
    body::{Body, to_bytes},
    http::Request,
};
use realms_service::{Database, router};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

struct Fixture {
    dir: TempDir,
    app: Router,
}
impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let app = router(Database::open(dir.path().join("test.db")).unwrap());
        Self { dir, app }
    }
    fn reopen(&self) -> Router {
        router(Database::open(self.dir.path().join("test.db")).unwrap())
    }
}
async fn request(app: &Router, path: &str, body: Option<Value>) -> (u16, Value) {
    let mut req = Request::builder().uri(path);
    let payload = if let Some(value) = body {
        req = req
            .method("POST")
            .header("content-type", "application/json");
        Body::from(value.to_string())
    } else {
        Body::empty()
    };
    let response = app
        .clone()
        .oneshot(req.body(payload).unwrap())
        .await
        .unwrap();
    (
        response.status().as_u16(),
        serde_json::from_slice(
            &to_bytes(response.into_body(), 4 * 1024 * 1024)
                .await
                .unwrap(),
        )
        .unwrap(),
    )
}
async fn post(app: &Router, path: &str, body: Value) -> Value {
    let (status, result) = request(app, path, Some(body)).await;
    assert_eq!(status, 201, "{path} {result}");
    result
}
async fn get(app: &Router, path: &str) -> Value {
    let (s, v) = request(app, path, None).await;
    assert_eq!(s, 200, "{path} {v}");
    v
}
const BOOK: &str = "/v1/monographs/book";
const EDITIONS: &str = "/v1/monographs/book/editions";
async fn book(app: &Router) {
    post(
        app,
        "/v1/monographs",
        json!({"id":"book","title":"Measurements"}),
    )
    .await;
}
fn publication(id: &str, head: Option<&str>, ids: &[&str]) -> Value {
    json!({"id":id,"expected_head":head,"assertions":ids,"narrative":"Draft α"})
}
async fn seed(app: &Router) {
    book(app).await;
    for id in ["x", "y"] {
        post(app, "/v1/entities", json!({"id":id,"label":id})).await;
    }
    for (id, content) in [("ev1", "測定\r\nα\0"), ("ev2", "amended")] {
        post(
            app,
            "/v1/evidence",
            json!({"id":id,"source_id":"benchmark","source_uri":"urn:benchmark","content":content}),
        )
        .await;
    }
    for (id, subject, kind, value) in [
        ("to", "x", "entity", "y"),
        ("text", "x", "text", "observation"),
        ("self", "x", "entity", "x"),
        ("from", "y", "entity", "x"),
        ("parallel", "x", "entity", "y"),
    ] {
        post(app,"/v1/assertions",json!({"id":id,"subject":subject,"predicate":"references","value":{"kind":kind,"value":value},"author":"curator","evidence":["ev2","ev1"]})).await;
    }
}
#[tokio::test]
async fn evidence_and_editions_survive_reopen() {
    let f = Fixture::new();
    seed(&f.app).await;
    let first = publication("first", None, &["to", "text"]);
    let original = post(&f.app, EDITIONS, first.clone()).await;
    post(
        &f.app,
        EDITIONS,
        publication("second", Some("first"), &["from"]),
    )
    .await;
    drop(f.app);
    let app = router(Database::open(f.dir.path().join("test.db")).unwrap());
    let old = get(&app, &format!("{EDITIONS}/first")).await;
    assert_eq!(old, original);
    assert_eq!(old["assertions"], json!(["to", "text"]));
    let claim = get(&app, "/v1/assertions/to").await;
    assert_eq!(claim["evidence"], json!(["ev2", "ev1"]));
    assert_eq!(claim["author"], "curator");
    let evidence = get(&app, "/v1/evidence/ev1").await;
    assert_eq!(evidence["content"], "測定\r\nα\0");
    assert_eq!(
        evidence["sha256"],
        "707d583b4fa3dcc093a251daa0e08590dabea1170494b8bda452b8857a82e155"
    );
    assert_eq!(
        request(&app, EDITIONS, Some(first.clone())).await,
        (200, original)
    );
    for (field, changed) in [
        ("expected_head", json!("second")),
        ("narrative", json!("changed")),
        ("assertions", json!(["text", "to"])),
    ] {
        let mut other = first.clone();
        other[field] = changed;
        assert_eq!(request(&app, EDITIONS, Some(other)).await.0, 409);
    }
    assert_eq!(get(&app, BOOK).await["head"], "second");
}
#[tokio::test]
async fn invalid_references_roll_back_publication() {
    let f = Fixture::new();
    seed(&f.app).await;
    for (ids, code) in [(vec!["to", "missing"], 422), (vec!["to", "to"], 422)] {
        assert_eq!(
            request(&f.app, EDITIONS, Some(publication("first", None, &ids)))
                .await
                .0,
            code
        );
        assert_eq!(
            request(&f.app, &format!("{EDITIONS}/first"), None).await.0,
            404
        );
        assert_eq!(get(&f.app, BOOK).await["head"], Value::Null);
    }
    post(&f.app, EDITIONS, publication("first", None, &["from"])).await;
    assert_eq!(
        get(&f.app, &format!("{EDITIONS}/first/atlas/x?direction=out")).await["edges"],
        json!([])
    );
}
#[tokio::test]
async fn competing_heads_have_one_winner() {
    let f = Fixture::new();
    book(&f.app).await;
    let other = f.reopen();
    let (one, two) = tokio::join!(
        request(&f.app, EDITIONS, Some(publication("one", None, &[]))),
        request(&other, EDITIONS, Some(publication("two", None, &[])))
    );
    let (winner, loser) = if one.0 == 201 { (one, two) } else { (two, one) };
    assert_eq!((winner.0, loser.0), (201, 409));
    assert_eq!(get(&f.app, BOOK).await["head"], winner.1["id"]);
}
#[tokio::test]
async fn atlas_scopes_direction_and_strict_cursor() {
    let f = Fixture::new();
    let app = &f.app;
    seed(app).await;
    post(
        app,
        EDITIONS,
        publication("first", None, &["to", "text", "self", "from", "parallel"]),
    )
    .await;
    post(
        app,
        EDITIONS,
        publication("second", Some("first"), &["text"]),
    )
    .await;
    post(app, "/v1/monographs", json!({"id":"other","title":"Other"})).await;
    post(
        app,
        "/v1/monographs/other/editions",
        publication("first", None, &["from"]),
    )
    .await;
    for (direction, expected) in [
        ("out", vec![(0, "to"), (2, "self"), (4, "parallel")]),
        ("in", vec![(2, "self"), (3, "from")]),
    ] {
        let path = format!("{EDITIONS}/first/atlas/x?direction={direction}&limit=1");
        let mut page = path.clone();
        for (index, (ordinal, id)) in expected.iter().enumerate() {
            let body = get(app, &page).await;
            let edges = body["edges"].as_array().unwrap();
            assert_eq!(edges.len(), 1);
            assert_eq!(edges[0]["ordinal"], *ordinal);
            assert_eq!(edges[0]["assertion_id"], *id);
            let cursor = &body["next_after"];
            if index + 1 == expected.len() {
                assert!(cursor.is_null());
            } else {
                assert_eq!(cursor, ordinal);
                page = format!("{path}&after={cursor}");
            }
        }
    }
    assert_eq!(
        get(app, &format!("{EDITIONS}/second/atlas/x?direction=in")).await["edges"],
        json!([])
    );
    for query in [
        "direction=out&limit=0",
        "direction=in&limit=101",
        "direction=in&after=-1",
        "direction=both",
        "",
    ] {
        let (status, body) = request(app, &format!("{EDITIONS}/first/atlas/x?{query}"), None).await;
        assert!([400, 422].contains(&status));
        assert!(body["error"]["code"].is_string());
    }
}
