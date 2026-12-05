//! Browser-independent presentation data and graph projection.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AtlasNode {
    pub id: String,
    pub label: String,
    pub description: String,
    #[serde(default)]
    pub draftable: bool,
    pub color: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AtlasEdge {
    pub from: String,
    pub to: String,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct AtlasData {
    pub nodes: Vec<AtlasNode>,
    pub edges: Vec<AtlasEdge>,
    pub selected: Option<String>,
    pub scope: Option<Vec<String>>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct StudioData {
    pub id: String,
    pub edition_id: String,
    pub saved: bool,
    pub title: String,
    pub summary: String,
    pub selected: Vec<String>,
    pub nodes: Vec<AtlasNode>,
    pub edges: Vec<AtlasEdge>,
    pub expected_head: Option<String>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub yaw: f64,
    pub tilt: f64,
}
impl Camera {
    pub const FLAT: Self = Self {
        yaw: 0.0,
        tilt: 0.0,
    };
    pub const TILTED: Self = Self {
        yaw: -0.16,
        tilt: 0.91,
    };
    pub fn interpolate(self, target: Self, progress: f64) -> Self {
        let t = 1.0 - (1.0 - progress.clamp(0.0, 1.0)).powi(3);
        Self {
            yaw: self.yaw + (target.yaw - self.yaw) * t,
            tilt: self.tilt + (target.tilt - self.tilt) * t,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenPoint {
    pub x: f64,
    pub y: f64,
}
/// Orthographic projection: screen scale is independent of depth.
pub fn project(point: Point, camera: Camera) -> ScreenPoint {
    let (sy, cy) = camera.yaw.sin_cos();
    let (st, ct) = camera.tilt.sin_cos();
    let x = point.x * cy - point.y * sy;
    let y = point.x * sy + point.y * cy;
    ScreenPoint {
        x: 340.0 + x,
        y: 210.0 + y * ct - point.z * st + 35.0 * st,
    }
}
pub fn world(node: &AtlasNode) -> Point {
    Point {
        x: (node.x - 335.0) * 0.98,
        y: (node.y - 224.0) * 0.87,
        z: node.z,
    }
}
/// Restrict the graph to the supplied scope and only edges with both ends visible.
pub fn scoped(data: &AtlasData, use_scope: bool) -> (Vec<AtlasNode>, Vec<AtlasEdge>) {
    let permitted: Option<HashSet<&str>> = if use_scope {
        data.scope
            .as_ref()
            .map(|s| s.iter().map(String::as_str).collect())
    } else {
        None
    };
    let nodes: Vec<_> = data
        .nodes
        .iter()
        .filter(|n| permitted.as_ref().is_none_or(|p| p.contains(n.id.as_str())))
        .cloned()
        .collect();
    let ids: HashSet<_> = nodes.iter().map(|n| n.id.as_str()).collect();
    let edges = data
        .edges
        .iter()
        .filter(|e| ids.contains(e.from.as_str()) && ids.contains(e.to.as_str()))
        .cloned()
        .collect();
    (nodes, edges)
}
pub fn selected_links(edges: &[AtlasEdge], selected: &[String]) -> usize {
    let ids: HashSet<_> = selected.iter().map(String::as_str).collect();
    edges
        .iter()
        .filter(|e| ids.contains(e.from.as_str()) && ids.contains(e.to.as_str()))
        .count()
}
/// Parse the legacy export without assigning meaning to fields not yet mapped.
/// Reject non-object documents and bound input before it reaches a JSON parser.
pub fn parse_legacy_export(
    input: &str,
) -> Result<serde_json::Map<String, serde_json::Value>, &'static str> {
    if input.len() > 1_048_576 {
        return Err("Legacy export exceeds one megabyte");
    }
    serde_json::from_str::<serde_json::Value>(input)
        .map_err(|_| "Invalid legacy JSON")?
        .as_object()
        .cloned()
        .ok_or("Legacy export must be a JSON object")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orthographic_projection_has_constant_depth_scale() {
        let camera = Camera::TILTED;
        let a = project(
            Point {
                x: 3.0,
                y: 4.0,
                z: 1.0,
            },
            camera,
        );
        let b = project(
            Point {
                x: 3.0,
                y: 4.0,
                z: 21.0,
            },
            camera,
        );
        assert!((a.x - b.x).abs() < 1e-10);
        assert!((a.y - b.y - 20.0 * camera.tilt.sin()).abs() < 1e-10);
        assert_eq!(Camera::FLAT.interpolate(camera, 0.0), Camera::FLAT);
        assert_eq!(Camera::FLAT.interpolate(camera, 1.0), camera);
    }
    #[test]
    fn graph_scope_never_leaves_dangling_edges() {
        let node = |id: &str| AtlasNode {
            id: id.into(),
            label: id.into(),
            description: String::new(),
            draftable: true,
            color: String::new(),
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        let graph = AtlasData {
            nodes: vec![node("a"), node("b"), node("c")],
            edges: vec![
                AtlasEdge {
                    from: "a".into(),
                    to: "b".into(),
                },
                AtlasEdge {
                    from: "a".into(),
                    to: "c".into(),
                },
            ],
            scope: Some(vec!["a".into(), "b".into()]),
            selected: None,
        };
        let (nodes, edges) = scoped(&graph, true);
        assert_eq!(nodes.len(), 2);
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].to, "b");
        assert_eq!(scoped(&graph, false).1.len(), 2);
    }
    #[test]
    fn legacy_json_is_object_and_bounded() {
        assert!(parse_legacy_export("[]").is_err());
        assert!(parse_legacy_export("{").is_err());
        assert_eq!(
            parse_legacy_export("{\"drafts\":[]}").unwrap()["drafts"],
            serde_json::json!([])
        );
        assert!(parse_legacy_export(&" ".repeat(1_048_577)).is_err());
    }
}
