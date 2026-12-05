//! Application ports shared by HTTP and server-rendered consumers.
pub use realms_core::*;
use std::{future::Future, pin::Pin};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Invalid(String),
    Conflict(String),
    Missing(String),
    Busy,
    Internal,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(s) | Self::Conflict(s) | Self::Missing(s) => f.write_str(s),
            Self::Busy => f.write_str("database busy"),
            Self::Internal => f.write_str("database operation failed"),
        }
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T>> + Send + 'a>>;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Published {
    pub created: bool,
    pub edition: Edition,
}

/// All reads and writes use the same port regardless of the delivery adapter.
/// Implementations must perform publication's replay check, head comparison, reference checks,
/// insert, and head update atomically. Lists use stable ID order and exclusive cursors.
pub trait Service: Send + Sync {
    fn health(&self) -> BoxFuture<'_, ()>;
    fn create_entity(&self, input: Entity) -> BoxFuture<'_, Entity>;
    fn entity(&self, id: String) -> BoxFuture<'_, Entity>;
    fn create_evidence(&self, input: EvidenceInput) -> BoxFuture<'_, Evidence>;
    fn evidence(&self, id: String) -> BoxFuture<'_, Evidence>;
    fn create_assertion(&self, input: Assertion) -> BoxFuture<'_, Assertion>;
    fn assertion(&self, id: String) -> BoxFuture<'_, Assertion>;
    fn create_monograph(&self, input: MonographInput) -> BoxFuture<'_, Monograph>;
    fn monograph(&self, id: String) -> BoxFuture<'_, Monograph>;
    fn publish(&self, book: String, input: Publish) -> BoxFuture<'_, Published>;
    fn edition(&self, book: String, edition: String) -> BoxFuture<'_, Edition>;
    /// Evidence in selection and citation order; raw evidence content is capped
    /// at 1 MiB per page. Continuations are exclusive and must make progress.
    fn edition_evidence(
        &self,
        book: String,
        edition: String,
        page: EvidenceRequest,
    ) -> BoxFuture<'_, EvidencePage>;
    fn atlas_edges(
        &self,
        book: String,
        edition: String,
        entity: String,
        page: Page,
    ) -> BoxFuture<'_, EdgePage>;
    fn library(&self, filter: LibraryFilter, page: ListRequest)
    -> BoxFuture<'_, List<LibraryItem>>;
    fn editions(&self, book: String, page: ListRequest) -> BoxFuture<'_, List<Edition>>;
    fn chapters(
        &self,
        book: String,
        edition: String,
        page: ChapterRequest,
    ) -> BoxFuture<'_, ChapterPage>;
    fn passage(&self, reference: PassageRef) -> BoxFuture<'_, Passage>;
    fn comparison(&self, id: String) -> BoxFuture<'_, Comparison>;
    fn passage_comparisons(
        &self,
        reference: PassageRef,
        page: ListRequest,
    ) -> BoxFuture<'_, List<Comparison>>;
    fn related_works(
        &self,
        reference: PassageRef,
        page: ListRequest,
    ) -> BoxFuture<'_, List<LibraryItem>>;
    fn comparisons(&self, page: ListRequest) -> BoxFuture<'_, List<Comparison>>;
    fn atlas_view(&self, book: String, edition: String, page: Page) -> BoxFuture<'_, EditionAtlas>;
    /// Global graph topics include isolated topics and use exclusive ID order.
    fn atlas_topic(&self, id: String) -> BoxFuture<'_, AtlasNode>;
    fn atlas_topics(&self, page: ListRequest) -> BoxFuture<'_, List<AtlasNode>>;
    /// Global links use exclusive lexicographic source/target order.
    fn atlas_links(&self, page: AtlasLinkRequest) -> BoxFuture<'_, AtlasLinkPage>;
    fn atlas_neighbors(&self, id: String, page: ListRequest) -> BoxFuture<'_, List<AtlasNode>>;
    fn curators(&self, page: ListRequest) -> BoxFuture<'_, List<Curator>>;
    fn draft(&self, id: String) -> BoxFuture<'_, Draft>;
    fn drafts(&self, page: ListRequest) -> BoxFuture<'_, List<Draft>>;
    fn save_draft(&self, draft: Draft) -> BoxFuture<'_, Draft>;
    /// Atomically snapshots the draft and chapters, validates references, and advances the head.
    /// Identical edition retries replay even after the head moves; stale heads conflict.
    fn publish_draft(&self, input: DraftPublication) -> BoxFuture<'_, Published>;
    fn delete_draft(&self, id: String) -> BoxFuture<'_, ()>;
    fn notes(&self, reference: PassageRef, page: ListRequest) -> BoxFuture<'_, List<Note>>;
    fn save_note(&self, note: Note) -> BoxFuture<'_, Note>;
    fn delete_note(&self, id: String) -> BoxFuture<'_, ()>;
    fn preferences(&self) -> BoxFuture<'_, Preferences>;
    fn save_preferences(&self, prefs: Preferences) -> BoxFuture<'_, Preferences>;
    fn bookmarks(&self, page: ListRequest) -> BoxFuture<'_, List<String>>;
    fn set_bookmark(&self, book: String, saved: bool) -> BoxFuture<'_, ()>;
    fn imports(&self, page: ListRequest) -> BoxFuture<'_, List<Import>>;
    fn save_import(&self, import: Import) -> BoxFuture<'_, Import>;
    /// Import and report are atomic; same ID and source replay the stored report,
    /// different source under an existing ID conflicts. Existing user data is never overwritten.
    fn import_legacy(&self, input: LegacyImport) -> BoxFuture<'_, ImportReport>;
}
