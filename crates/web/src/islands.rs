//! Hydrated controls; all data crosses the island boundary as JSON.
use leptos::prelude::*;
use realms_ui_model::{
    AtlasData, AtlasNode, Camera, Point, StudioData, project, scoped, selected_links, world,
};
use std::collections::HashMap;

fn animate_camera(camera: RwSignal<Camera>, generation: RwSignal<u32>, target: Camera) {
    generation.update(|g| *g = g.wrapping_add(1));
    let token = generation.get_untracked();
    #[cfg(feature = "hydrate")]
    let reduced = leptos::web_sys::window()
        .and_then(|w| {
            w.match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|m| m.matches());
    #[cfg(not(feature = "hydrate"))]
    let reduced = true;
    if reduced {
        camera.set(target);
        return;
    }
    let from = camera.get_untracked();
    fn step(
        camera: RwSignal<Camera>,
        generation: RwSignal<u32>,
        token: u32,
        from: Camera,
        target: Camera,
        frame: u32,
    ) {
        request_animation_frame(move || {
            if generation.try_get_untracked() != Some(token) {
                return;
            }
            camera.set(from.interpolate(target, frame as f64 / 24.0));
            if frame < 24 {
                step(camera, generation, token, from, target, frame + 1);
            }
        });
    }
    step(camera, generation, token, from, target, 1);
}

fn node_point(node: &AtlasNode, camera: Camera) -> (f64, f64) {
    let point = project(world(node), camera);
    (point.x, point.y)
}

#[island]
pub fn AtlasIsland(data: String) -> impl IntoView {
    let data = serde_json::from_str::<AtlasData>(&data).unwrap_or_default();
    let initial = data
        .selected
        .clone()
        .filter(|id| data.nodes.iter().any(|n| &n.id == id))
        .or_else(|| data.nodes.first().map(|n| n.id.clone()))
        .unwrap_or_default();
    let data = StoredValue::new(data);
    let selected = RwSignal::new(initial);
    let tilted = RwSignal::new(false);
    let camera = RwSignal::new(Camera::FLAT);
    let generation = RwSignal::new(0_u32);
    let visible = move || data.with_value(|data| scoped(data, false));
    let selection = move |id: String| selected.set(id);
    view! {
      <div class="atlas-controls">
        <span class="muted text-sm">{move || { let (n,e) = visible(); format!("{} concepts · {} connections on this page", n.len(),e.len()) }}</span>
      </div>
      <div class="atlas-grid">
        <section class="graph-panel" aria-label="Knowledge graph">
          <div class="scene-toolbar"><h2>"Graph view"</h2><div class="camera-segment" role="group" aria-label="Graph view">
            <button type="button" aria-pressed=move || (!tilted.get()).to_string() on:click=move |_| { tilted.set(false); animate_camera(camera, generation, Camera::FLAT); }>"Flat"</button>
            <button type="button" aria-pressed=move || tilted.get().to_string() on:click=move |_| { tilted.set(true); animate_camera(camera, generation, Camera::TILTED); }>"Tilted"</button>
          </div></div>
          <svg viewBox="0 0 680 420" class="atlas-svg" style=move || format!("--atlas-depth:{}",camera.get().tilt.sin()) aria-label="Interactive concept graph">
            {move || {
              let (nodes,edges) = visible();
              let locations: HashMap<String,(f64,f64)> = nodes.iter().map(|n| (n.id.clone(),node_point(n,camera.get()))).collect();
              let floor = [Point{x:-266.0,y:-164.0,z:0.0},Point{x:266.0,y:-164.0,z:0.0},Point{x:266.0,y:164.0,z:0.0},Point{x:-266.0,y:164.0,z:0.0}].iter().map(|p| {let p=project(*p,camera.get());format!("{},{}",p.x,p.y)}).collect::<Vec<_>>().join(" ");
              let depth_floor = [Point{x:-266.0,y:-164.0,z:-15.0},Point{x:266.0,y:-164.0,z:-15.0},Point{x:266.0,y:164.0,z:-15.0},Point{x:-266.0,y:164.0,z:-15.0}].iter().map(|p| {let p=project(*p,camera.get());format!("{},{}",p.x,p.y)}).collect::<Vec<_>>().join(" ");
              let grid = (-4..=4).map(|i| (Point{x:i as f64*60.0,y:-164.0,z:0.0},Point{x:i as f64*60.0,y:164.0,z:0.0})).chain((-3..=3).map(|i| (Point{x:-266.0,y:i as f64*45.0,z:0.0},Point{x:266.0,y:i as f64*45.0,z:0.0}))).map(|(a,b)| {let a=project(a,camera.get());let b=project(b,camera.get());view!{<line x1=a.x y1=a.y x2=b.x y2=b.y />}}).collect_view();
              let lines = edges.into_iter().filter_map(|e| {let (x1,y1)=*locations.get(&e.from)?;let (x2,y2)=*locations.get(&e.to)?;let a=e.from;let b=e.to;Some(view!{<line x1=x1 y1=y1 x2=x2 y2=y2 class="scene-link" class:selected=move || selected.with(|s| s == &a || s == &b) />})}).collect_view();
              let glyphs = nodes.into_iter().map(|node| {
                let (x,y)=locations[&node.id]; let p=project(Point{z:0.0,..world(&node)},camera.get());
                let id = node.id.clone(); let id_click=id.clone(); let id_key=id.clone(); let id_active=id.clone(); let id_press=id.clone(); let label=node.label.clone();
                view! {<g>
                  <line class="scene-stem" x1=p.x y1=p.y x2=x y2=y />
                  <ellipse class="scene-foot" cx=p.x cy=p.y rx="7" ry="3" />
                  <g class="graph-node" class:focused=move || selected.with(|s| s == &id_active) role="button" tabindex="0" aria-label=format!("Inspect {label}") aria-pressed=move || selected.with(|s| (s == &id_press).to_string()) transform=format!("translate({x} {y})")
                     on:click=move |_| selection(id_click.clone()) on:keydown=move |ev| {if ev.key()=="Enter" || ev.key()==" " {ev.prevent_default(); selection(id_key.clone());}}>
                    <circle class="node-halo" r="18" fill=node.color.clone() /><circle class="node-hit" r="24" fill="transparent" /><circle class="node-core" r="7" fill=node.color /><text class="node-label" y="31" text-anchor="middle">{node.label}</text>
                  </g>
                </g>}
              }).collect_view();
              view! {<polygon class="atlas-floor-depth" points=depth_floor /><polygon class="atlas-floor" points=floor /><g class="scene-grid" aria-hidden="true">{grid}</g>{lines}{glyphs}}
            }}
          </svg>
          <div class="filter-row" role="group" aria-label="Concepts">{move || visible().0.into_iter().map(|n| {let id=n.id; let pressed=id.clone();view!{<button type="button" class="chip" aria-pressed=move || selected.with(|s| (s==&pressed).to_string()) on:click=move |_| selection(id.clone())><span class="subject-dot" style=format!("background:{}",n.color)></span>{n.label}</button>}}).collect_view()}</div>
        </section>
        <aside class="concept-panel" aria-label="Selected concept">
          {move || {let (nodes,edges)=visible();let id=selected.get();let node=nodes.iter().find(|n| n.id==id).cloned();let index: HashMap<_,_> = nodes.iter().map(|n| (n.id.as_str(), n)).collect();let neighbors=edges.iter().filter_map(|e| if e.from==id {Some(e.to.as_str())} else if e.to==id {Some(e.from.as_str())} else {None}).filter_map(|id|index.get(id).copied()).cloned().collect::<Vec<_>>();node.map(|n|view!{<p class="eyebrow">"Selected concept"</p><h2>{n.label}</h2><p class="muted">{n.description}</p>{n.draftable.then(||view!{<a class="btn" href=format!("/studio?subject={}", n.id)>"Add to studio draft"</a>})}<p class="eyebrow">"Linked concepts"</p>{neighbors.into_iter().map(|n| {let id=n.id;view!{<button type="button" class="side-link" on:click=move |_| selection(id.clone())>{n.label}</button>}}).collect_view()}})}}
        </aside>
      </div>
    }
}

#[island]
pub fn StudioIsland(data: String) -> impl IntoView {
    let data = serde_json::from_str::<StudioData>(&data).unwrap_or_default();
    let draft_id = data.id.clone();
    let saved = data.saved;
    let title = RwSignal::new(data.title.clone());
    let summary = RwSignal::new(data.summary.clone());
    let selected = RwSignal::new(data.selected.clone());
    let nodes = StoredValue::new(data.nodes);
    let edges = StoredValue::new(data.edges);
    view! {
      <form method="post" action="/actions/draft" class="studio-grid">
        <section class="form-panel">
          <input type="hidden" name="id" value=data.id />
          <input type="hidden" name="edition_id" value=data.edition_id />
          <input type="hidden" name="subjects" value=move || selected.with(|s| s.join(",")) />
          <input type="hidden" name="expected_head" value=data.expected_head.unwrap_or_default() />
          <label for="draft-title">"Monograph title"</label>
          <input id="draft-title" name="title" maxlength="160" required value=title.get_untracked() on:input=move |ev| title.set(event_target_value(&ev)) />
          <label for="draft-summary">"Intent & scope"</label>
          <textarea id="draft-summary" name="summary" rows="4" maxlength="3000" on:input=move |ev| summary.set(event_target_value(&ev))>{summary.get_untracked()}</textarea>
          <h2>"Concepts"</h2><p class="muted text-sm">"Select concepts to reference in your draft."</p>
          <div class="subject-list">{nodes.with_value(|ns| ns.clone()).into_iter().map(|n| {let id=n.id.clone();let is_checked=selected.with_untracked(|s|s.contains(&id));view!{<label class="subject-option"><input type="checkbox" value=n.id checked=is_checked on:change=move |ev| {let checked=event_target_checked(&ev);selected.update(|s| {s.retain(|v|v!=&id);if checked {s.push(id.clone())}})} /><span class="subject-dot" style=format!("background:{}",n.color)></span><span><strong>{n.label}</strong><small>{n.description}</small></span></label>}}).collect_view()}</div>
          <button type="submit" class="btn btn-primary">"Save draft"</button>
          <button type="submit" formaction="/actions/publish">"Publish"</button><p class="muted text-sm">"Save your draft before publishing."</p>
          <button type="submit" formaction="/actions/export">"Export manifest"</button>
        </section>
        <aside class="preview-panel" aria-live="polite"><p class="eyebrow">"Preview"</p><h2>{move || if title.get().trim().is_empty() {"Untitled monograph".to_string()} else {title.get()}}</h2><p class="muted text-sm">{move || format!("{} concepts · {} links on this graph page",selected.with(Vec::len),edges.with_value(|e|selected.with(|s|selected_links(e,s))))}</p><div class="filter-row">{move || nodes.with_value(|ns|ns.iter().filter(|n|selected.with(|s|s.contains(&n.id))).map(|n|view!{<span class="chip selected">{n.label.clone()}</span>}).collect_view())}</div><p class="preview-summary">{move || summary.get()}</p></aside>
      </form>
      {saved.then(|| view! {<form method="post" action="/actions/delete-draft"><input type="hidden" name="id" value=draft_id /><button type="submit" class="btn">"Delete draft"</button></form>})}
    }
}

#[cfg(all(test, feature = "ssr"))]
mod tests {
    use super::*;

    #[test]
    fn studio_link_requires_draftable_node() {
        let render = |draftable| {
            let data = AtlasData {
                nodes: vec![AtlasNode {
                    id: "node".into(),
                    label: "Node".into(),
                    description: String::new(),
                    color: "red".into(),
                    x: 0.,
                    y: 0.,
                    z: 0.,
                    draftable,
                }],
                ..Default::default()
            };
            let json = serde_json::to_string(&data).unwrap();
            view! { <AtlasIsland data=json /> }.to_html()
        };
        assert!(render(true).contains("Add to studio draft"));
        assert!(!render(false).contains("Add to studio draft"));
    }
}
