//! Import the original browser's complete saved-state JSON without client scripting.
use std::sync::Arc;

use axum::{
    Router,
    extract::{DefaultBodyLimit, Multipart, State},
    http::StatusCode,
    response::{Html, IntoResponse, Response},
    routing::{get, post},
};
use realms_app::{Error, ImportReport, LegacyImport, LegacyState, Service};
use sha2::{Digest, Sha256};

const MAX_SOURCE: usize = 1024 * 1024;

/// Merge with the SSR router and apply the same-origin guard to the combined router.
pub fn router(service: Arc<dyn Service>) -> Router {
    Router::new()
        .route("/transfer", get(form))
        .route("/actions/import-legacy", post(import))
        // Multipart framing needs space in addition to the source itself.
        .layer(DefaultBodyLimit::max(MAX_SOURCE + 65536))
        .with_state(service)
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn page(title: &str, content: &str) -> Html<String> {
    Html(format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{} · Realms</title><link rel=\"stylesheet\" href=\"/style/app.css\"></head><body><main class=\"site-main\"><nav><a href=\"/studio\">← Studio</a></nav><h1>{}</h1>{content}</main></body></html>",
        escape(title),
        escape(title)
    ))
}
async fn form() -> Html<String> {
    page(
        "Import previous browser data",
        "<p>Choose a JSON export from the earlier Realms browser, or paste its contents. The original source is retained for recovery.</p><form action=\"/actions/import-legacy\" method=\"post\" enctype=\"multipart/form-data\"><p><label for=\"legacy-file\">JSON export file</label><br><input id=\"legacy-file\" type=\"file\" name=\"file\" accept=\"application/json,.json\"></p><p><label for=\"legacy-source\">Or paste JSON</label><br><textarea id=\"legacy-source\" name=\"source\" rows=\"12\" style=\"width:100%;max-width:48rem;box-sizing:border-box\"></textarea></p><button class=\"btn btn-primary\" type=\"submit\">Import data</button></form>",
    )
}
fn fail(status: StatusCode, message: &str) -> Response {
    (
        status,
        page(
            "Import could not be completed",
            &format!(
                "<p role=\"alert\">{}</p><p><a href=\"/transfer\">Try again</a></p>",
                escape(message)
            ),
        ),
    )
        .into_response()
}
async fn import(
    State(service): State<Arc<dyn Service>>,
    multipart: Result<Multipart, axum::extract::multipart::MultipartRejection>,
) -> Response {
    let mut multipart = match multipart {
        Ok(m) => m,
        Err(_) => {
            return fail(
                StatusCode::BAD_REQUEST,
                "Choose a file or paste a JSON export.",
            );
        }
    };
    let (mut file, mut pasted) = (None, None);
    loop {
        let field = match multipart.next_field().await {
            Ok(Some(f)) => f,
            Ok(None) => break,
            Err(_) => {
                return fail(
                    StatusCode::BAD_REQUEST,
                    "Could not read the form, or it exceeds the size limit.",
                );
            }
        };
        let name = field.name().unwrap_or("").to_owned();
        let has_file = field.file_name().is_some_and(|name| !name.is_empty());
        if name != "source" && name != "file" {
            return fail(StatusCode::BAD_REQUEST, "Unexpected form field.");
        }
        if name == "file" && !has_file {
            continue;
        }
        let bytes = match field.bytes().await {
            Ok(b) => b,
            Err(_) => {
                return fail(
                    StatusCode::BAD_REQUEST,
                    "Could not read the form, or it exceeds the size limit.",
                );
            }
        };
        if bytes.len() > MAX_SOURCE {
            return fail(
                StatusCode::PAYLOAD_TOO_LARGE,
                "The export exceeds one mebibyte.",
            );
        }
        let source = match String::from_utf8(bytes.to_vec()) {
            Ok(s) => s,
            Err(_) => {
                return fail(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "The export must be UTF-8 JSON.",
                );
            }
        };
        let target = if name == "file" {
            &mut file
        } else {
            &mut pasted
        };
        if target.replace(source).is_some() {
            return fail(StatusCode::BAD_REQUEST, "Duplicate form field.");
        }
    }
    let pasted = pasted.filter(|s| !s.trim().is_empty());
    let source = match (file, pasted) {
        (Some(_), Some(_)) => {
            return fail(
                StatusCode::BAD_REQUEST,
                "Choose a file or paste JSON, not both.",
            );
        }
        (Some(s), None) | (None, Some(s)) if !s.trim().is_empty() => s,
        _ => {
            return fail(
                StatusCode::BAD_REQUEST,
                "Choose a file or paste a JSON export.",
            );
        }
    };
    let state: LegacyState = match serde_json::from_str(&source) {
        Ok(state) => state,
        Err(e) => {
            return fail(
                StatusCode::UNPROCESSABLE_ENTITY,
                &format!("Invalid legacy saved-state JSON: {e}"),
            );
        }
    };
    let digest = Sha256::digest(source.as_bytes());
    use std::fmt::Write;
    let mut id = String::from("legacy-");
    for byte in digest {
        write!(id, "{byte:02x}").expect("writing to a String cannot fail");
    }
    match service
        .import_legacy(LegacyImport { id, source, state })
        .await
    {
        Ok(report) => report_page(report).into_response(),
        Err(e) => {
            let status = match e {
                Error::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
                Error::Conflict(_) => StatusCode::CONFLICT,
                Error::Missing(_) => StatusCode::NOT_FOUND,
                Error::Busy => StatusCode::SERVICE_UNAVAILABLE,
                Error::Internal => StatusCode::INTERNAL_SERVER_ERROR,
            };
            fail(status, &e.to_string())
        }
    }
}
fn report_page(report: ImportReport) -> Html<String> {
    let skipped = report.skipped;
    let mut content = format!(
        "<p>{}</p><dl><dt>Imported</dt><dd>{}</dd><dt>Skipped (already present)</dt><dd>{skipped}</dd><dt>Collisions</dt><dd>{}</dd><dt>Unresolved</dt><dd>{}</dd></dl>",
        if report.replayed {
            "This exact export was already imported; showing its original report."
        } else {
            "The import is complete."
        },
        report.imported,
        report.collisions.len(),
        report.unresolved.len()
    );
    for (title, issues) in [
        ("Collisions", report.collisions),
        ("Unresolved", report.unresolved),
    ] {
        if !issues.is_empty() {
            content.push_str(&format!("<h2>{title}</h2><ul>"));
            for issue in issues {
                content.push_str(&format!(
                    "<li>{} {}: {}</li>",
                    escape(&issue.kind),
                    escape(&issue.id),
                    escape(&issue.reason)
                ));
            }
            content.push_str("</ul>");
        }
    }
    content.push_str("<p><a href=\"/studio\">Return to Studio</a> · <a href=\"/transfer\">Import another export</a></p>");
    page("Import report", &content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use realms_app::*;
    use std::sync::Mutex;
    use tower::ServiceExt;
    #[derive(Default)]
    struct Stub(Mutex<Vec<LegacyImport>>);
    #[allow(unused_variables)]
    impl Service for Stub {
        fn health(&self) -> BoxFuture<'_, ()> {
            Box::pin(async { panic!("unexpected health") })
        }
        fn create_entity(&self, input: Entity) -> BoxFuture<'_, Entity> {
            Box::pin(async { panic!("unexpected create_entity") })
        }
        fn entity(&self, id: String) -> BoxFuture<'_, Entity> {
            Box::pin(async { panic!("unexpected entity") })
        }
        fn create_evidence(&self, input: EvidenceInput) -> BoxFuture<'_, Evidence> {
            Box::pin(async { panic!("unexpected create_evidence") })
        }
        fn evidence(&self, id: String) -> BoxFuture<'_, Evidence> {
            Box::pin(async { panic!("unexpected evidence") })
        }
        fn create_assertion(&self, input: Assertion) -> BoxFuture<'_, Assertion> {
            Box::pin(async { panic!("unexpected create_assertion") })
        }
        fn assertion(&self, id: String) -> BoxFuture<'_, Assertion> {
            Box::pin(async { panic!("unexpected assertion") })
        }
        fn create_monograph(&self, input: MonographInput) -> BoxFuture<'_, Monograph> {
            Box::pin(async { panic!("unexpected create_monograph") })
        }
        fn monograph(&self, id: String) -> BoxFuture<'_, Monograph> {
            Box::pin(async { panic!("unexpected monograph") })
        }
        fn publish(&self, book: String, input: Publish) -> BoxFuture<'_, Published> {
            Box::pin(async { panic!("unexpected publish") })
        }
        fn edition(&self, book: String, edition: String) -> BoxFuture<'_, Edition> {
            Box::pin(async { panic!("unexpected edition") })
        }
        fn edition_evidence(
            &self,
            book: String,
            edition: String,
            page: EvidenceRequest,
        ) -> BoxFuture<'_, EvidencePage> {
            Box::pin(async { panic!("unexpected edition_evidence") })
        }
        fn atlas_edges(
            &self,
            book: String,
            edition: String,
            entity: String,
            page: Page,
        ) -> BoxFuture<'_, EdgePage> {
            Box::pin(async { panic!("unexpected atlas_edges") })
        }
        fn library(
            &self,
            filter: LibraryFilter,
            page: ListRequest,
        ) -> BoxFuture<'_, List<LibraryItem>> {
            Box::pin(async { panic!("unexpected library") })
        }
        fn editions(&self, book: String, page: ListRequest) -> BoxFuture<'_, List<Edition>> {
            Box::pin(async { panic!("unexpected editions") })
        }
        fn chapters(
            &self,
            book: String,
            edition: String,
            page: ChapterRequest,
        ) -> BoxFuture<'_, ChapterPage> {
            Box::pin(async { panic!("unexpected chapters") })
        }
        fn passage(&self, reference: PassageRef) -> BoxFuture<'_, Passage> {
            Box::pin(async { panic!("unexpected passage") })
        }
        fn comparison(&self, id: String) -> BoxFuture<'_, Comparison> {
            Box::pin(async { panic!("unexpected comparison") })
        }
        fn passage_comparisons(
            &self,
            reference: PassageRef,
            page: ListRequest,
        ) -> BoxFuture<'_, List<Comparison>> {
            Box::pin(async { panic!("unexpected passage_comparisons") })
        }
        fn related_works(
            &self,
            reference: PassageRef,
            page: ListRequest,
        ) -> BoxFuture<'_, List<LibraryItem>> {
            Box::pin(async { panic!("unexpected related_works") })
        }
        fn comparisons(&self, page: ListRequest) -> BoxFuture<'_, List<Comparison>> {
            Box::pin(async { panic!("unexpected comparisons") })
        }
        fn atlas_view(
            &self,
            book: String,
            edition: String,
            page: Page,
        ) -> BoxFuture<'_, EditionAtlas> {
            Box::pin(async { panic!("unexpected atlas_view") })
        }
        fn atlas_topic(&self, id: String) -> BoxFuture<'_, AtlasNode> {
            Box::pin(async { panic!("unexpected atlas_topic") })
        }
        fn atlas_topics(&self, page: ListRequest) -> BoxFuture<'_, List<AtlasNode>> {
            Box::pin(async { panic!("unexpected atlas_topics") })
        }
        fn atlas_links(&self, page: AtlasLinkRequest) -> BoxFuture<'_, AtlasLinkPage> {
            Box::pin(async { panic!("unexpected atlas_links") })
        }
        fn atlas_neighbors(&self, id: String, page: ListRequest) -> BoxFuture<'_, List<AtlasNode>> {
            Box::pin(async { panic!("unexpected atlas_neighbors") })
        }
        fn curators(&self, page: ListRequest) -> BoxFuture<'_, List<Curator>> {
            Box::pin(async { panic!("unexpected curators") })
        }
        fn draft(&self, id: String) -> BoxFuture<'_, Draft> {
            Box::pin(async { panic!("unexpected draft") })
        }
        fn drafts(&self, page: ListRequest) -> BoxFuture<'_, List<Draft>> {
            Box::pin(async { panic!("unexpected drafts") })
        }
        fn save_draft(&self, draft: Draft) -> BoxFuture<'_, Draft> {
            Box::pin(async { panic!("unexpected save_draft") })
        }
        fn publish_draft(&self, input: DraftPublication) -> BoxFuture<'_, Published> {
            Box::pin(async { panic!("unexpected publish_draft") })
        }
        fn delete_draft(&self, id: String) -> BoxFuture<'_, ()> {
            Box::pin(async { panic!("unexpected delete_draft") })
        }
        fn notes(&self, reference: PassageRef, page: ListRequest) -> BoxFuture<'_, List<Note>> {
            Box::pin(async { panic!("unexpected notes") })
        }
        fn save_note(&self, note: Note) -> BoxFuture<'_, Note> {
            Box::pin(async { panic!("unexpected save_note") })
        }
        fn delete_note(&self, id: String) -> BoxFuture<'_, ()> {
            Box::pin(async { panic!("unexpected delete_note") })
        }
        fn preferences(&self) -> BoxFuture<'_, Preferences> {
            Box::pin(async { panic!("unexpected preferences") })
        }
        fn save_preferences(&self, prefs: Preferences) -> BoxFuture<'_, Preferences> {
            Box::pin(async { panic!("unexpected save_preferences") })
        }
        fn bookmarks(&self, page: ListRequest) -> BoxFuture<'_, List<String>> {
            Box::pin(async { panic!("unexpected bookmarks") })
        }
        fn set_bookmark(&self, book: String, saved: bool) -> BoxFuture<'_, ()> {
            Box::pin(async { panic!("unexpected set_bookmark") })
        }
        fn imports(&self, page: ListRequest) -> BoxFuture<'_, List<Import>> {
            Box::pin(async { panic!("unexpected imports") })
        }
        fn save_import(&self, import: Import) -> BoxFuture<'_, Import> {
            Box::pin(async { panic!("unexpected save_import") })
        }
        fn import_legacy(&self, input: LegacyImport) -> BoxFuture<'_, ImportReport> {
            self.0.lock().unwrap().push(input);
            Box::pin(async {
                Ok(ImportReport {
                    id: "report".into(),
                    replayed: false,
                    imported: 2,
                    skipped: 3,
                    collisions: vec![ImportIssue {
                        kind: "draft".into(),
                        id: "<bad>".into(),
                        reason: "exists".into(),
                    }],
                    unresolved: vec![],
                })
            })
        }
    }
    const SOURCE: &str = r#"{"bookId":"book","chapter":0,"drafts":[],"annotations":[{"id":"n","book":"book","chapter":0,"edition":2,"text":"hello"}],"theme":"editorial","bookmarks":[],"future":{"opaque":"preserve"}}"#;
    fn multipart(name: &str, file: bool, source: &str) -> Request<Body> {
        let filename = if file {
            "; filename=\"legacy.json\""
        } else {
            ""
        };
        let body = format!(
            "--boundary\r\nContent-Disposition: form-data; name=\"{name}\"{filename}\r\n\r\n{source}\r\n--boundary--\r\n"
        );
        Request::builder()
            .method("POST")
            .uri("/actions/import-legacy")
            .header("content-type", "multipart/form-data; boundary=boundary")
            .body(Body::from(body))
            .unwrap()
    }
    #[tokio::test]
    async fn paste_and_file_import_preserve_raw_and_report() {
        for file in [false, true] {
            let stub = Arc::new(Stub::default());
            let app = router(stub.clone());
            let response = app
                .oneshot(multipart(
                    if file { "file" } else { "source" },
                    file,
                    SOURCE,
                ))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let body = String::from_utf8(
                to_bytes(response.into_body(), 16384)
                    .await
                    .unwrap()
                    .to_vec(),
            )
            .unwrap();
            assert!(body.contains("<dd>2</dd>"));
            assert!(body.contains("<dd>3</dd>"));
            assert!(body.contains("&lt;bad&gt;"));
            assert!(!body.contains("<bad>"));
            let captured = stub.0.lock().unwrap();
            assert_eq!(captured[0].source, SOURCE);
            assert_eq!(captured[0].state.annotations[0].edition, Some(2));
            assert!(captured[0].id.starts_with("legacy-"));
        }
    }
    #[tokio::test]
    async fn invalid_json_does_not_import() {
        let stub = Arc::new(Stub::default());
        let response = router(stub.clone())
            .oneshot(multipart("source", false, "{bad"))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert!(stub.0.lock().unwrap().is_empty());
    }
}
