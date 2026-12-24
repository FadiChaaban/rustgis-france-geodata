//! Interactive side-panel tree and status state builder.

use rustgis_plugin::{Node, Panel, Request};

use crate::{MANIFEST, catalog, presets, wfs};

/// Builds the full `France Open Data` side panel state, including the searchable
/// layer catalogue tree and live status summary.
pub fn build_panel(req: &Request, note: Option<&str>) -> Panel {
    let basemap_nodes = catalog::BASEMAPS
        .iter()
        .map(|l| Node::new(l.id, req.tr(MANIFEST, l.name, &[])));
    let overlay_nodes = catalog::OVERLAYS
        .iter()
        .map(|l| Node::new(l.id, req.tr(MANIFEST, l.name, &[])));
    let wfs_nodes = wfs::WFS_LAYERS
        .iter()
        .map(|l| Node::new(l.id, req.tr(MANIFEST, l.name, &[])));
    let place_nodes = presets::PRESETS
        .iter()
        .map(|p| Node::new(p.id, req.tr(MANIFEST, p.name, &[])));

    let tree = [
        Node::new("group-basemaps", req.tr(MANIFEST, "Basemaps", &[]))
            .count(catalog::BASEMAPS.len() as u64)
            .children(basemap_nodes),
        Node::new("group-overlays", req.tr(MANIFEST, "Overlays", &[]))
            .count(catalog::OVERLAYS.len() as u64)
            .children(overlay_nodes),
        Node::new("group-wfs", req.tr(MANIFEST, "Vector Data (WFS)", &[]))
            .count(wfs::WFS_LAYERS.len() as u64)
            .children(wfs_nodes),
        Node::new("group-places", req.tr(MANIFEST, "Places", &[]))
            .count(presets::PRESETS.len() as u64)
            .children(place_nodes),
    ];

    let selected = req.panel_str("catalogue");
    let can_add = selected.is_some_and(is_leaf_id);

    let status = build_status_text(req, selected, note);

    Panel::new()
        .nodes("catalogue", tree)
        .text("status", status)
        .enabled("add-selected", can_add)
}

/// Returns true if `id` is an actionable catalog item (not a category folder node).
pub fn is_leaf_id(id: &str) -> bool {
    catalog::find_tile_layer(id).is_some() || wfs::find(id).is_some() || presets::find(id).is_some()
}

fn build_status_text(req: &Request, selected: Option<&str>, note: Option<&str>) -> String {
    let mut lines: Vec<String> = Vec::new();

    if let Some(msg) = note {
        lines.push(msg.to_string());
    }

    if let Some(id) = selected {
        if let Some(layer) = catalog::find_tile_layer(id) {
            let label = req.tr(MANIFEST, layer.name, &[]);
            lines.push(req.tr(
                MANIFEST,
                "Selected: {name} (WMTS z{min}-{max})",
                &[
                    ("name", &label),
                    ("min", &layer.min_zoom.to_string()),
                    ("max", &layer.max_zoom.to_string()),
                ],
            ));
        } else if let Some(layer) = wfs::find(id) {
            let label = req.tr(MANIFEST, layer.name, &[]);
            lines.push(req.tr(
                MANIFEST,
                "Selected: {name} (WFS max {max} km²)",
                &[
                    ("name", &label),
                    ("max", &format!("{:.0}", layer.max_area_km2)),
                ],
            ));
        } else if let Some(place) = presets::find(id) {
            let label = req.tr(MANIFEST, place.name, &[]);
            lines.push(req.tr(MANIFEST, "Selected place: {name}", &[("name", &label)]));
        }
    } else {
        lines.push(req.tr(
            MANIFEST,
            "Choose a layer or place from the catalog above.",
            &[],
        ));
    }

    if let Some(aoi) = wfs::panel_aoi_bbox(req) {
        lines.push(req.tr(MANIFEST, "Picked AOI: {bbox}", &[("bbox", &aoi.summary())]));
    } else {
        lines.push(req.tr(
            MANIFEST,
            "AOI: current map view (or click Pick AOI on map).",
            &[],
        ));
    }

    lines.push(String::from(catalog::ATTRIBUTION));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaf_check_distinguishes_groups_from_items() {
        assert!(!is_leaf_id("group-basemaps"));
        assert!(!is_leaf_id("group-wfs"));
        assert!(is_leaf_id("plan-ign"));
        assert!(is_leaf_id("overlay-cadastre"));
        assert!(is_leaf_id("wfs-parcels"));
        assert!(is_leaf_id("place-paris"));
    }
}
