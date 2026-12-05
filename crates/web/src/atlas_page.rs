//! Server-side Atlas page construction. Each request reads bounded pages only.
use crate::islands::AtlasIsland;
use leptos::prelude::*;
use realms_app::{
    AtlasLinkCursor, AtlasLinkRequest, Direction, Error, ListRequest, Page, Preferences, Result,
    Service,
};
use realms_ui_model::{AtlasData, AtlasEdge, AtlasNode};
use serde::Deserialize;
use std::collections::BTreeMap;

const LIMIT: u16 = 100;

#[derive(Debug, Default, Deserialize)]
pub struct AtlasQuery {
    pub book: Option<String>,
    pub edition: Option<String>,
    pub after: Option<i64>,
    pub source: Option<String>,
    pub target: Option<String>,
    pub topics_after: Option<String>,
}

fn node(n: realms_app::AtlasNode) -> AtlasNode {
    AtlasNode {
        id: n.id,
        label: n.name,
        description: n.description,
        draftable: n.draftable,
        color: n.color,
        x: n.x,
        y: n.y,
        z: n.z,
    }
}
fn add_nodes(index: &mut BTreeMap<String, AtlasNode>, nodes: Vec<realms_app::AtlasNode>) {
    for n in nodes {
        let n = node(n);
        index.insert(n.id.clone(), n);
    }
}
fn list(after: Option<String>) -> ListRequest {
    ListRequest {
        after,
        limit: LIMIT,
    }
}

/// The Studio loads one page of topics and links; selected IDs are carried separately.
pub async fn studio_graph(
    service: &dyn Service,
    selected: &[String],
    topics_after: Option<String>,
) -> Result<(Vec<AtlasNode>, Vec<AtlasEdge>, Option<String>)> {
    if selected.len() > 100 {
        return Err(Error::Invalid(
            "At most 100 draft subjects are permitted".into(),
        ));
    }
    let topics = service.atlas_topics(list(topics_after)).await?;
    let next_topics = topics.next_after.clone();
    let links = service
        .atlas_links(AtlasLinkRequest {
            after: None,
            limit: LIMIT,
        })
        .await?;
    let mut nodes = BTreeMap::new();
    add_nodes(&mut nodes, topics.items);
    for id in selected {
        if !nodes.contains_key(id) {
            add_nodes(&mut nodes, vec![service.atlas_topic(id.clone()).await?]);
        }
    }
    Ok((
        nodes.into_values().collect(),
        links
            .items
            .into_iter()
            .map(|e| AtlasEdge {
                from: e.from,
                to: e.to,
            })
            .collect(),
        next_topics,
    ))
}

/// Renders one global or edition-pinned graph page. Cursors are exclusive.
pub async fn render_atlas(
    service: &dyn Service,
    prefs: &Preferences,
    q: AtlasQuery,
) -> Result<String> {
    let mut current = prefs
        .current_passage
        .as_ref()
        .map(|p| (p.monograph_id.clone(), p.edition_id.clone()));
    let mut nodes = BTreeMap::new();
    let (edges, label, next_links, next_topics, reading) = if let Some(book) = q.book.as_ref() {
        if q.source.is_some() || q.target.is_some() || q.topics_after.is_some() {
            return Err(Error::Invalid(
                "Global cursors cannot be used in an edition scope".into(),
            ));
        }
        let work = service.monograph(book.clone()).await?;
        let edition = q
            .edition
            .clone()
            .or(work.head)
            .ok_or_else(|| Error::Missing("Monograph has no published edition".into()))?;
        current = Some((book.clone(), edition.clone()));
        let page = service
            .atlas_view(
                book.clone(),
                edition.clone(),
                Page {
                    direction: Direction::Out,
                    after: q.after,
                    limit: Some(LIMIT),
                },
            )
            .await?;
        add_nodes(&mut nodes, page.nodes);
        let edges = page
            .edges
            .into_iter()
            .map(|e| AtlasEdge {
                from: e.subject,
                to: e.object,
            })
            .collect();
        let next = page
            .next_after
            .map(|after| format!("/atlas?book={book}&edition={edition}&after={after}"));
        (
            edges,
            format!("{} · edition {}", work.title, edition),
            next,
            None,
            Some(format!("/read/{book}?edition={edition}")),
        )
    } else {
        if q.edition.is_some() || q.after.is_some() {
            return Err(Error::Invalid(
                "Edition and edition cursor require a monograph".into(),
            ));
        }
        let cursor = match (q.source.clone(), q.target.clone()) {
            (Some(source), Some(target)) => Some(AtlasLinkCursor { source, target }),
            (None, None) => None,
            _ => {
                return Err(Error::Invalid(
                    "Both link cursor fields are required".into(),
                ));
            }
        };
        let topics = service.atlas_topics(list(q.topics_after.clone())).await?;
        let links = service
            .atlas_links(AtlasLinkRequest {
                after: cursor.clone(),
                limit: LIMIT,
            })
            .await?;
        add_nodes(&mut nodes, topics.items);
        add_nodes(&mut nodes, links.nodes);
        let edges = links
            .items
            .into_iter()
            .map(|e| AtlasEdge {
                from: e.from,
                to: e.to,
            })
            .collect();
        let next = links.next_after.map(|c| {
            let topics = q
                .topics_after
                .as_ref()
                .map(|t| format!("&topics_after={t}"))
                .unwrap_or_default();
            format!("/atlas?source={}&target={}{}", c.source, c.target, topics)
        });
        let next_topics = topics.next_after.map(|t| {
            let links = cursor
                .as_ref()
                .map(|c| format!("&source={}&target={}", c.source, c.target))
                .unwrap_or_default();
            format!("/atlas?topics_after={t}{links}")
        });
        (
            edges,
            "Shared knowledge network".into(),
            next,
            next_topics,
            None,
        )
    };
    let in_edition = q.book.is_some();
    let data = serde_json::to_string(&AtlasData {
        nodes: nodes.into_values().collect(),
        edges,
        selected: None,
        scope: None,
    })
    .map_err(|_| Error::Internal)?;
    let current_link =
        current.map(|(book, edition)| format!("/atlas?book={book}&edition={edition}"));
    Ok(view! {
      <header class="page-heading"><div><h1>"The atlas"</h1><p class="muted">{label}</p></div></header>
      <nav class="filter-row" aria-label="Graph scope"><a class="chip" aria-current=(!in_edition).then_some("page") href="/atlas">"All knowledge"</a>{current_link.map(|href|view!{<a class="chip" aria-current=in_edition.then_some("page") href=href>"Current monograph"</a>})}</nav>
      {reading.map(|href|view!{<p><a class="btn" href=href>"Read this edition"</a></p>})}
      <AtlasIsland data=data/>
      <nav class="filter-row" aria-label="Atlas pages">{next_links.map(|href|view!{<a class="btn" href=href>"Next connections"</a>})}{next_topics.map(|href|view!{<a class="btn" href=href>"Next concepts"</a>})}</nav>
    }.to_html())
}
