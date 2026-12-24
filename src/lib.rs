//! France Open Data — Sandboxed WebAssembly plugin for RustGIS.
//!
//! Provides keyless access to France's official IGN Géoplateforme open geospatial
//! services (WMTS basemaps, transparent raster overlays, guarded WFS GeoJSON vector
//! layers) plus a pure-WASM parcel area summary geoprocessing tool.

pub mod catalog;
pub mod panel;
pub mod presets;
pub mod tools;
pub mod wfs;

/// Embedded manifest used for runtime bilingual (`en` / `fr`) message translation.
pub const MANIFEST: &str = include_str!("../plugin.json");

#[cfg(not(test))]
mod entry {
    use rustgis_plugin::{Kind, Request, Value, host, json};

    use crate::{MANIFEST, catalog, panel, presets, tools, wfs};

    fn handle(req: Request) -> Result<Value, String> {
        match req.kind {
            Kind::Tool => handle_tool(&req),
            Kind::Command => handle_command(&req),
        }
    }

    fn handle_tool(req: &Request) -> Result<Value, String> {
        match req.id.as_str() {
            "parcel-summary" => tools::run_parcel_summary(req),
            other => Err(format!("unknown tool '{other}'")),
        }
    }

    fn handle_command(req: &Request) -> Result<Value, String> {
        match req.id.as_str() {
            "panel-state" => {
                let p = panel::build_panel(req, None);
                Ok(p.answer(json!({"ok": true})))
            }
            "add-selected" => {
                let Some(id) = req.panel_str("catalogue") else {
                    let msg = req.tr(
                        MANIFEST,
                        "Select a layer or place from the catalog first.",
                        &[],
                    );
                    notify_error(&msg);
                    return Ok(panel::build_panel(req, Some(&msg)).answer(json!({"added": false})));
                };
                if !panel::is_leaf_id(id) {
                    let msg = req.tr(
                        MANIFEST,
                        "Select an individual layer or place, not a category folder.",
                        &[],
                    );
                    notify_error(&msg);
                    return Ok(panel::build_panel(req, Some(&msg)).answer(json!({"added": false})));
                }
                dispatch_item(req, id)
            }
            "clear-overlays" => clear_overlays(req),
            id => dispatch_item(req, id),
        }
    }

    fn dispatch_item(req: &Request, id: &str) -> Result<Value, String> {
        if let Some(tile) = catalog::find_tile_layer(id) {
            return add_tile_layer(req, tile);
        }
        if let Some(layer) = wfs::find(id) {
            return add_wfs_layer(req, layer);
        }
        if let Some(place) = presets::find(id) {
            return zoom_to_place(req, place);
        }
        Err(format!("unknown command '{id}'"))
    }

    fn add_tile_layer(req: &Request, layer: &catalog::TileLayer) -> Result<Value, String> {
        let custom_name = req.str("name").map(str::trim).filter(|s| !s.is_empty());
        let stack_basemap = req.bool("add").unwrap_or(false);
        let params = layer.add_tiles_params(custom_name, stack_basemap);
        let out = host::run("map.addTiles", params)?;
        let display_name = custom_name
            .map(str::to_string)
            .unwrap_or_else(|| req.tr(MANIFEST, layer.name, &[]));
        let msg = req.tr(MANIFEST, "Added {name}.", &[("name", &display_name)]);
        host::notify(&msg);
        let p = panel::build_panel(req, Some(&msg));
        Ok(p.answer(json!({
            "layer": layer.id,
            "wmts": layer.wmts_layer,
            "result": out
        })))
    }

    fn add_wfs_layer(req: &Request, layer: &wfs::WfsLayer) -> Result<Value, String> {
        let bbox = resolve_wfs_bbox(req)?;
        let area = bbox.area_km2();
        if area > layer.max_area_km2 {
            let msg = req.tr(
            MANIFEST,
            "Area too large ({area} km², max {max} km²) for {name}. Zoom in or pick a smaller box on the map.",
            &[
                ("area", &format!("{area:.1}")),
                ("max", &format!("{:.0}", layer.max_area_km2)),
                ("name", &req.tr(MANIFEST, layer.name, &[])),
            ],
        );
            notify_error(&msg);
            return Err(msg);
        }

        let limit = wfs::resolve_limit(req, layer.default_limit);
        let url = wfs::build_get_feature_url(layer, bbox, limit);
        let display_name = req
            .str("name")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| req.tr(MANIFEST, layer.name, &[]));
        let zoom = req.bool("zoom").unwrap_or(false);

        let out = host::run(
            "layer.addUrl",
            json!({
                "url": url,
                "name": display_name,
                "zoom": zoom
            }),
        )?;

        let pending = out.get("pending").and_then(Value::as_bool).unwrap_or(false);
        let msg = if pending {
            req.tr(
                MANIFEST,
                "Downloading {name} (max {limit} features)...",
                &[("name", &display_name), ("limit", &limit.to_string())],
            )
        } else {
            req.tr(
                MANIFEST,
                "Loaded {name} (max {limit} features).",
                &[("name", &display_name), ("limit", &limit.to_string())],
            )
        };
        host::notify(&msg);

        let p = panel::build_panel(req, Some(&msg));
        Ok(p.answer(json!({
            "layer": layer.id,
            "typeName": layer.type_name,
            "limit": limit,
            "areaKm2": (area * 100.0).round() / 100.0,
            "pending": pending,
            "result": out
        })))
    }

    fn resolve_wfs_bbox(req: &Request) -> Result<wfs::Bbox, String> {
        if let Some(bbox) = req.params.get("bbox").and_then(wfs::parse_bbox_value) {
            return Ok(bbox);
        }
        if let Some(bbox) = wfs::panel_aoi_bbox(req) {
            return Ok(bbox);
        }
        let view = host::view()?;
        wfs::bbox_from_view(&view).ok_or_else(|| {
            let msg = req.tr(
            MANIFEST,
            "Could not determine a valid map area. Zoom to France or pick an AOI box on the map.",
            &[],
        );
            notify_error(&msg);
            msg
        })
    }

    fn zoom_to_place(req: &Request, place: &presets::PlacePreset) -> Result<Value, String> {
        let out = host::run("map.zoomToExtent", json!({"extent": place.extent}))?;
        let label = req.tr(MANIFEST, place.name, &[]);
        let msg = req.tr(MANIFEST, "Zoomed to {name}.", &[("name", &label)]);
        host::notify(&msg);
        let p = panel::build_panel(req, Some(&msg));
        Ok(p.answer(json!({
            "place": place.id,
            "extent": place.extent,
            "result": out
        })))
    }

    fn clear_overlays(req: &Request) -> Result<Value, String> {
        let tiles = host::run("map.tiles", json!({}))?;
        let mut removed: u32 = 0;
        if let Some(list) = tiles.as_array() {
            for tile in list {
                if let Some(id) = tile.get("id").and_then(Value::as_str)
                    && id.starts_with(catalog::OVERLAY_ID_PREFIX)
                {
                    let _ = host::run("map.removeTiles", json!({"id": id}));
                    removed += 1;
                }
            }
        }
        let msg = if removed == 0 {
            req.tr(MANIFEST, "No French overlays to remove.", &[])
        } else {
            req.tr(
                MANIFEST,
                "Removed {count} French overlay(s).",
                &[("count", &removed.to_string())],
            )
        };
        host::notify(&msg);
        let p = panel::build_panel(req, Some(&msg));
        Ok(p.answer(json!({"removed": removed})))
    }

    fn notify_error(text: &str) {
        let _ = host::call("host.notify", json!({"text": text, "error": true}));
    }

    rustgis_plugin::export!(handle);
}

#[cfg(test)]
mod test_host_stubs {
    #[unsafe(no_mangle)]
    pub extern "C" fn call(_ptr: *const u8, _len: usize) -> i32 {
        -1
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn result(_ptr: *mut u8) {}

    #[unsafe(no_mangle)]
    pub extern "C" fn log(_ptr: *const u8, _len: usize) {}
}
