//! End-to-end checks use a real browser, a disposable database, and the W3C WebDriver protocol.
use reqwest::blocking::Client;
use serde_json::{Value, json};
use std::{
    error::Error,
    io::Write,
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

type Result<T = ()> = std::result::Result<T, Box<dyn Error>>;
struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn port() -> Result<u16> {
    Ok(TcpListener::bind("127.0.0.1:0")?.local_addr()?.port())
}
fn await_url(client: &Client, url: &str) -> Result {
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if client
            .get(url)
            .send()
            .is_ok_and(|r| r.status().is_success())
        {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err(format!("timed out waiting for {url}").into())
}
fn service(binary: &Path, db: &Path, address: &str) -> Result<Process> {
    Ok(Process(
        Command::new(binary)
            .env("REALMS_DB", db)
            .env("REALMS_BIND", address)
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()?,
    ))
}
struct Browser {
    client: Client,
    base: String,
    session: String,
}
impl Browser {
    fn new(client: &Client, driver: &str, javascript: bool) -> Result<Self> {
        let mut options = json!({"args":["--headless=new", "--no-sandbox", "--disable-dev-shm-usage", "--window-size=1280,900"]});
        if !javascript {
            options["prefs"] = json!({"profile.managed_default_content_settings.javascript": 2});
        }
        let response = client.post(format!("{driver}/session")).json(&json!({"capabilities":{"alwaysMatch":{"browserName":"chrome", "goog:loggingPrefs":{"browser":"ALL"}, "goog:chromeOptions":options}}})).send()?;
        let status = response.status();
        let body: Value = response.json()?;
        if !status.is_success() {
            return Err(format!("WebDriver session: {status} {body}").into());
        }
        let session = body["value"]["sessionId"]
            .as_str()
            .ok_or("missing WebDriver session ID")?
            .to_owned();
        Ok(Self {
            client: client.clone(),
            base: driver.into(),
            session,
        })
    }
    fn request(&self, method: reqwest::Method, path: &str, body: Option<Value>) -> Result<Value> {
        let url = format!("{}/session/{}{}", self.base, self.session, path);
        let mut req = self.client.request(method, url);
        if let Some(body) = body {
            req = req.json(&body);
        }
        let response = req.send()?;
        let status = response.status();
        let value: Value = response.json()?;
        if !status.is_success() {
            return Err(format!("WebDriver {path}: {status} {value}").into());
        }
        Ok(value["value"].clone())
    }
    fn post(&self, path: &str, body: Value) -> Result<Value> {
        self.request(reqwest::Method::POST, path, Some(body))
    }
    fn get(&self, path: &str) -> Result<Value> {
        self.request(reqwest::Method::GET, path, None)
    }
    fn navigate(&self, url: &str) -> Result {
        self.post("/url", json!({"url":url}))?;
        Ok(())
    }
    fn element(&self, css: &str) -> Result<String> {
        let value = self.post("/element", json!({"using":"css selector", "value":css}))?;
        Ok(value["element-6066-11e4-a52e-4f735466cecf"]
            .as_str()
            .ok_or("missing element ID")?
            .to_owned())
    }
    fn click(&self, css: &str) -> Result {
        let id = self.element(css)?;
        self.post("/execute/sync", json!({"script":"arguments[0].scrollIntoView({behavior:'instant',block:'center',inline:'nearest'});", "args":[{"element-6066-11e4-a52e-4f735466cecf":id}]}))?;
        if let Err(error) = self.post(&format!("/element/{id}/click"), json!({})) {
            let screenshot = self.get("/screenshot").ok();
            let path = std::env::temp_dir().join("realms-e2e-failure.png");
            if let Some(encoded) = screenshot.as_ref().and_then(Value::as_str)
                && let Ok(file) = std::fs::File::create(&path)
                && let Ok(mut decoder) = Command::new("base64")
                    .arg("--decode")
                    .stdin(Stdio::piped())
                    .stdout(file)
                    .spawn()
            {
                if let Some(mut input) = decoder.stdin.take() {
                    let _ = input.write_all(encoded.as_bytes());
                }
                let _ = decoder.wait();
            }
            return Err(format!("click {css}: {error}; screenshot: {}", path.display()).into());
        }
        Ok(())
    }
    fn text(&self, css: &str) -> Result<String> {
        let id = self.element(css)?;
        Ok(self
            .get(&format!("/element/{id}/text"))?
            .as_str()
            .unwrap_or_default()
            .to_owned())
    }
    fn attr(&self, css: &str, name: &str) -> Result<String> {
        let id = self.element(css)?;
        Ok(self
            .get(&format!("/element/{id}/attribute/{name}"))?
            .as_str()
            .unwrap_or_default()
            .to_owned())
    }
    fn fill(&self, css: &str, value: &str) -> Result {
        let id = self.element(css)?;
        self.post(&format!("/element/{id}/clear"), json!({}))?;
        self.post(&format!("/element/{id}/value"), json!({"text":value}))?;
        Ok(())
    }
    fn url(&self) -> Result<String> {
        Ok(self.get("/url")?.as_str().unwrap_or_default().to_owned())
    }
}
impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.request(reqwest::Method::DELETE, "", None);
    }
}

pub fn run() -> Result {
    let root = crate::root();
    crate::leptos(&["build"])?;
    let metadata: Value = serde_json::from_slice(
        &Command::new("cargo")
            .current_dir(&root)
            .args(["metadata", "--format-version", "1", "--no-deps"])
            .output()?
            .stdout,
    )?;
    let binary = PathBuf::from(
        metadata["target_directory"]
            .as_str()
            .ok_or("missing cargo target_directory")?,
    )
    .join("debug/realms-service");
    let temp = tempfile::tempdir()?;
    let db = temp.path().join("fixture.sqlite3");
    let seeded = Command::new(&binary)
        .arg("seed")
        .env("REALMS_DB", &db)
        .status()?;
    if !seeded.success() {
        return Err("could not seed browser fixture".into());
    }
    let address = format!("127.0.0.1:{}", port()?);
    let base = format!("http://{address}");
    let mut server = service(&binary, &db, &address)?;
    let client = Client::builder().timeout(Duration::from_secs(10)).build()?;
    await_url(&client, &format!("{base}/healthz"))?;
    let driver_address = format!("127.0.0.1:{}", port()?);
    let driver_url = format!("http://{driver_address}");
    let _driver = Process(
        Command::new("chromedriver")
            .arg(format!(
                "--port={}",
                driver_address.rsplit(':').next().unwrap()
            ))
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("chromedriver is required on PATH: {e}"))?,
    );
    await_url(&client, &format!("{driver_url}/status"))?;
    let browser = Browser::new(&client, &driver_url, true)?;
    // Each destination must render an actual server-side main landmark and heading.
    for path in [
        "/library",
        "/atlas",
        "/archive",
        "/curators",
        "/studio",
        "/read/fabric?edition=3&chapter=2",
    ] {
        browser.navigate(&format!("{base}{path}"))?;
        if browser.text("main h1")?.trim().is_empty() {
            return Err(format!("empty heading on {path}").into());
        }
    }
    browser.navigate(&format!("{base}/atlas"))?;
    let floor = browser.attr("polygon.atlas-floor", "points")?;
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        browser.click(".camera-segment button:nth-child(2)")?;
        thread::sleep(Duration::from_millis(300));
        if browser.attr("polygon.atlas-floor", "points")? != floor {
            break;
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "Atlas geometry did not change; hydration may have failed; browser logs: {}",
                browser
                    .post("/log", json!({"type":"browser"}))
                    .unwrap_or_default()
            )
            .into());
        }
    }
    let selected = browser.text(".concept-panel h2")?;
    browser.click("[aria-label='Concepts'] button:nth-child(2)")?;
    if browser.text(".concept-panel h2")? == selected {
        return Err("Atlas concept selection did not update its panel".into());
    }
    browser.click("[aria-label='Concepts'] button:nth-child(1)")?;
    let before_keyboard = browser.text(".concept-panel h2")?;
    browser.post(
        "/execute/sync",
        json!({"script":"document.querySelector('.graph-node').focus()", "args":[]}),
    )?;
    browser.post("/actions", json!({"actions":[{"type":"key","id":"keyboard","actions":[{"type":"keyDown","value":"\u{e004}"},{"type":"keyUp","value":"\u{e004}"},{"type":"keyDown","value":"\u{e007}"},{"type":"keyUp","value":"\u{e007}"}]}]}))?;
    if browser.text(".concept-panel h2")? == before_keyboard {
        return Err("Tab and Enter did not select the next Atlas node".into());
    }
    browser.navigate(&format!("{base}/read/fabric?edition=3&chapter=2"))?;
    browser.click("details summary")?;
    let comparison = browser.text("details .passage-pair")?;
    if !comparison.contains("fabric") || !comparison.contains("latent") {
        return Err(format!("comparison missing either passage: {comparison}").into());
    }
    let note = "A browser test note that survives restart";
    browser.fill("textarea[name=text]", note)?;
    browser.click("form[action='/actions/note'] button")?;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if browser.text("main").is_ok_and(|text| text.contains(note)) {
            break;
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "saved annotation not shown at {}: {}",
                browser.url()?,
                browser.text("body")?
            )
            .into());
        }
        thread::sleep(Duration::from_millis(50));
    }

    // WebDriver's history commands exercise browser navigation independently of OS shortcuts.
    browser.navigate(&format!("{base}/library"))?;
    browser.navigate(&format!("{base}/archive"))?;
    browser.post("/back", json!({}))?;
    if !browser.url()?.contains("/library") {
        return Err("history back did not restore library".into());
    }
    browser.post("/forward", json!({}))?;
    if !browser.url()?.contains("/archive") {
        return Err("history forward did not restore archive".into());
    }
    browser.post("/window/rect", json!({"width":390,"height":844}))?;
    browser.navigate(&format!("{base}/read/fabric?edition=3&chapter=2"))?;
    browser.click("details summary")?;
    if !browser.text("details .passage-pair")?.contains("latent") {
        return Err("phone comparison is missing".into());
    }
    browser.element("main")?;
    browser.post("/window/rect", json!({"width":1280,"height":900}))?;
    browser.navigate(&format!("{base}/studio"))?;
    let title = "Browser publication fixture";
    browser.fill("input[name=title]", title)?;
    browser.fill(
        "textarea[name=summary]",
        "Published by the browser verification.",
    )?;
    browser.click(".subject-option input[type=checkbox]")?;
    if !browser.text(".preview-panel")?.contains("1 concepts") {
        return Err("Studio live preview did not update after concept selection".into());
    }
    let subject = browser.attr("input[name=subjects]", "value")?;
    if subject.is_empty() {
        return Err("Studio did not serialize selected subject".into());
    }
    browser.click("form[action='/actions/draft'] button[type=submit]")?;
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if browser.url().is_ok_and(|url| url.contains("/studio?id="))
            && browser
                .attr("input[name=subjects]", "value")
                .is_ok_and(|value| value == subject)
        {
            break;
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "saved draft missing or subjects changed at {}",
                browser.url()?
            )
            .into());
        }
        thread::sleep(Duration::from_millis(50));
    }
    if browser.attr("input[name=subjects]", "value")? != subject {
        return Err("saved draft did not retain selected subject".into());
    }
    let draft_id = browser.attr("input[name=id]", "value")?;
    browser.click("button[formaction='/actions/publish']")?;
    let deadline = Instant::now() + Duration::from_secs(10);
    let published_url = loop {
        let url = browser.url()?;
        if url.contains("/read/") && browser.text("main").is_ok_and(|text| text.contains(title)) {
            break url;
        }
        if Instant::now() >= deadline {
            return Err(format!(
                "published draft did not open its reader at {url}: {}",
                browser.text("body")?
            )
            .into());
        }
        thread::sleep(Duration::from_millis(50));
    };

    // A repeated publication request must replay the same edition, while a new
    // edition based on the now-stale head must leave the draft intact.
    browser.navigate(&format!("{base}/studio?id={draft_id}"))?;
    let edition_id = browser.attr("input[name=edition_id]", "value")?;
    let expected_head = browser.attr("input[name=expected_head]", "value")?;
    let fields = [
        ("id", draft_id.as_str()),
        ("edition_id", edition_id.as_str()),
        ("expected_head", expected_head.as_str()),
        ("title", title),
        ("summary", "Published by the browser verification."),
        ("subjects", subject.as_str()),
    ];
    let no_redirect = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .build()?;
    let submit = |form: &[(&str, &str)]| {
        no_redirect
            .post(format!("{base}/actions/publish"))
            .header("Origin", &base)
            .form(form)
            .send()
    };
    let first = submit(&fields)?;
    let first_status = first.status();
    let location = first
        .headers()
        .get("location")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    if !first_status.is_redirection() || !location.contains(&edition_id) {
        return Err(format!("second publication failed: {first_status} {location}").into());
    }
    let replay = submit(&fields)?;
    if !replay.status().is_redirection()
        || replay
            .headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            != Some(location.as_str())
    {
        return Err("publication replay did not return the same edition".into());
    }
    let stale_edition = format!("{edition_id}-stale");
    let stale = [
        ("id", draft_id.as_str()),
        ("edition_id", stale_edition.as_str()),
        ("expected_head", expected_head.as_str()),
        ("title", title),
        ("summary", "Published by the browser verification."),
        ("subjects", subject.as_str()),
    ];
    let conflict = submit(&stale)?;
    if conflict.status() != reqwest::StatusCode::CONFLICT {
        return Err(format!(
            "stale publication returned {}, expected 409",
            conflict.status()
        )
        .into());
    }
    browser.navigate(&format!("{base}/studio?id={draft_id}"))?;
    if browser.attr("input[name=title]", "value")? != title {
        return Err("stale publication changed the draft".into());
    }

    // Import the same legacy source via paste and file upload; replay must be explicit.
    let legacy = r#"{"bookId":"fabric","chapter":0,"drafts":[{"id":"transfer-draft","title":"Transfer draft","subjects":[],"summary":"summary"}],"annotations":[{"id":"transfer-note","book":"fabric","chapter":0,"edition":2,"text":"A note"}],"theme":"editorial","bookmarks":["unknown-book"],"future":{"exact":"preserve"}}"#;
    for attempt in 0..3 {
        browser.navigate(&format!("{base}/transfer"))?;
        if attempt < 2 {
            browser.fill("#legacy-source", legacy)?;
        } else {
            let upload = temp.path().join("legacy.json");
            std::fs::write(&upload, legacy)?;
            let input = browser.element("#legacy-file")?;
            browser.post(
                &format!("/element/{input}/value"),
                json!({"text":upload.to_string_lossy()}),
            )?;
        }
        browser.click("form[action='/actions/import-legacy'] button")?;
        let deadline = Instant::now() + Duration::from_secs(10);
        let report = loop {
            let body = browser.text("body").unwrap_or_default();
            if body.contains("Import report") {
                break body;
            }
            if Instant::now() >= deadline {
                return Err(format!("legacy import did not produce a report: {body}").into());
            }
            thread::sleep(Duration::from_millis(50));
        };
        if !report.contains("unknown-book") || !report.contains("Unresolved") {
            return Err(format!("legacy report missing unresolved bookmark: {report}").into());
        }
        if attempt > 0 && !report.contains("already imported") {
            return Err(format!("legacy replay was not reported: {report}").into());
        }
    }
    let no_js = Browser::new(&client, &driver_url, false)?;
    no_js.navigate(&format!("{base}/library"))?;
    if no_js.text("main h1")?.trim().is_empty() {
        return Err("SSR landmark unavailable with JavaScript disabled".into());
    }
    drop(no_js);
    drop(server);
    server = service(&binary, &db, &address)?;
    await_url(&client, &format!("{base}/healthz"))?;
    browser.navigate(&format!("{base}/read/fabric?edition=3&chapter=2"))?;
    if !browser.text("main")?.contains(note) {
        return Err("annotation missing after restart".into());
    }
    browser.navigate(&published_url)?;
    if !browser.text("main")?.contains(title) {
        return Err("publication missing after restart".into());
    }
    drop(server);
    println!(
        "Browser checks passed: six destinations, comparison, notes, draft publication, legacy import and replay, keyboard selection, browser history, phone viewport, no-JavaScript SSR, and persistence after restart."
    );
    Ok(())
}
