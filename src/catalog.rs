//! Curated, live-verified IGN Géoplateforme WMTS basemaps and overlays
//! (Licence Ouverte Etalab 2.0, keyless, CORS `*`).

use rustgis_plugin::{Value, json};

/// Official keyless IGN Géoplateforme WMTS endpoint.
pub const WMTS_BASE_URL: &str = "https://data.geopf.fr/wmts";

/// Standard Etalab 2.0 attribution for IGN Géoplateforme layers.
pub const ATTRIBUTION: &str = "© IGN - Géoplateforme (Etalab 2.0)";

/// Consistent catalog id used for basemaps so switching basemaps cleanly replaces the previous one.
pub const BASEMAP_ID: &str = "france-geodata/basemap";

/// Prefix for overlay catalog ids so "Clear Overlays" only removes this plugin's overlays.
pub const OVERLAY_ID_PREFIX: &str = "france-geodata/overlay/";

/// Metropolitan France bounding box `[west, south, east, north]` in WGS84 degrees.
pub const FRANCE_BOUNDS: [f64; 4] = [-5.2, 41.3, 9.6, 51.1];

/// Role of a WMTS tile layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileRole {
    Basemap,
    Overlay,
}

/// Metadata for a verified IGN Géoplateforme WMTS tile layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileLayer {
    pub id: &'static str,
    pub name: &'static str,
    pub wmts_layer: &'static str,
    pub format: &'static str,
    pub style: &'static str,
    pub min_zoom: u8,
    pub max_zoom: u8,
    pub role: TileRole,
    pub default_opacity: f64,
}

impl TileLayer {
    /// Builds the WMTS KVP tile URL template using RustGIS `{z}`, `{y}`, `{x}` placeholders.
    pub fn tile_url(&self) -> String {
        format!(
            "{WMTS_BASE_URL}?SERVICE=WMTS&REQUEST=GetTile&VERSION=1.0.0&LAYER={}&STYLE={}&FORMAT={}&TILEMATRIXSET=PM&TILEMATRIX={{z}}&TILEROW={{y}}&TILECOL={{x}}",
            self.wmts_layer, self.style, self.format
        )
    }

    /// Catalog `id` passed to `map.addTiles`.
    pub fn catalog_id(&self) -> String {
        match self.role {
            TileRole::Basemap => String::from(BASEMAP_ID),
            TileRole::Overlay => format!("{OVERLAY_ID_PREFIX}{}", self.id),
        }
    }

    /// Builds the `map.addTiles` parameter object for this layer.
    pub fn add_tiles_params(&self, custom_name: Option<&str>, stack_basemap: bool) -> Value {
        let is_overlay = self.role == TileRole::Overlay;
        let replace = !is_overlay && !stack_basemap;
        let mut params = json!({
            "url": self.tile_url(),
            "kind": "raster",
            "name": custom_name.unwrap_or(self.name),
            "attribution": ATTRIBUTION,
            "minZoom": self.min_zoom,
            "maxZoom": self.max_zoom,
            "tileSize": 256,
            "bounds": FRANCE_BOUNDS,
            "overlay": is_overlay,
            "replace": replace,
            "id": self.catalog_id(),
            "anonymous": true
        });
        if (self.default_opacity - 1.0).abs() > f64::EPSILON {
            params["opacity"] = json!(self.default_opacity);
        }
        params
    }
}

/// Verified public IGN Géoplateforme WMTS basemaps (zero private/SCAN layers).
pub const BASEMAPS: &[TileLayer] = &[
    TileLayer {
        id: "plan-ign",
        name: "Plan IGN v2",
        wmts_layer: "GEOGRAPHICALGRIDSYSTEMS.PLANIGNV2",
        format: "image/png",
        style: "normal",
        min_zoom: 0,
        max_zoom: 19,
        role: TileRole::Basemap,
        default_opacity: 1.0,
    },
    TileLayer {
        id: "orthophotos",
        name: "IGN Aerial Orthophotos",
        wmts_layer: "ORTHOIMAGERY.ORTHOPHOTOS",
        format: "image/jpeg",
        style: "normal",
        min_zoom: 0,
        max_zoom: 19,
        role: TileRole::Basemap,
        default_opacity: 1.0,
    },
    TileLayer {
        id: "bd-ortho-20cm",
        name: "IGN BD ORTHO 20 cm",
        wmts_layer: "HR.ORTHOIMAGERY.ORTHOPHOTOS",
        format: "image/jpeg",
        style: "normal",
        min_zoom: 6,
        max_zoom: 19,
        role: TileRole::Basemap,
        default_opacity: 1.0,
    },
    TileLayer {
        id: "bd-ortho-irc",
        name: "IGN BD ORTHO Infrared (IRC)",
        wmts_layer: "ORTHOIMAGERY.ORTHOPHOTOS.IRC",
        format: "image/jpeg",
        style: "normal",
        min_zoom: 6,
        max_zoom: 19,
        role: TileRole::Basemap,
        default_opacity: 1.0,
    },
];

/// Verified public IGN Géoplateforme WMTS transparent overlays (stackable).
pub const OVERLAYS: &[TileLayer] = &[
    TileLayer {
        id: "overlay-cadastre",
        name: "IGN Cadastral Parcels",
        wmts_layer: "CADASTRALPARCELS.PARCELLAIRE_EXPRESS",
        format: "image/png",
        style: "normal",
        min_zoom: 0,
        max_zoom: 19,
        role: TileRole::Overlay,
        default_opacity: 1.0,
    },
    TileLayer {
        id: "overlay-admin",
        name: "IGN Administrative Boundaries",
        wmts_layer: "LIMITES_ADMINISTRATIVES_EXPRESS.LATEST",
        format: "image/png",
        style: "normal",
        min_zoom: 6,
        max_zoom: 16,
        role: TileRole::Overlay,
        default_opacity: 1.0,
    },
    TileLayer {
        id: "overlay-hillshade",
        name: "IGN Relief Hillshade",
        wmts_layer: "ELEVATION.ELEVATIONGRIDCOVERAGE.SHADOW",
        format: "image/png",
        style: "estompage_grayscale",
        min_zoom: 0,
        max_zoom: 15,
        role: TileRole::Overlay,
        default_opacity: 0.6,
    },
    TileLayer {
        id: "overlay-hydro",
        name: "IGN Hydrography",
        wmts_layer: "HYDROGRAPHY.HYDROGRAPHY",
        format: "image/png",
        style: "normal",
        min_zoom: 6,
        max_zoom: 18,
        role: TileRole::Overlay,
        default_opacity: 1.0,
    },
    TileLayer {
        id: "overlay-roads",
        name: "IGN Road Network",
        wmts_layer: "TRANSPORTNETWORKS.ROADS",
        format: "image/png",
        style: "normal",
        min_zoom: 6,
        max_zoom: 18,
        role: TileRole::Overlay,
        default_opacity: 1.0,
    },
    TileLayer {
        id: "overlay-railways",
        name: "IGN Railways",
        wmts_layer: "TRANSPORTNETWORKS.RAILWAYS",
        format: "image/png",
        style: "normal",
        min_zoom: 6,
        max_zoom: 18,
        role: TileRole::Overlay,
        default_opacity: 1.0,
    },
    TileLayer {
        id: "overlay-names",
        name: "IGN Place Names",
        wmts_layer: "GEOGRAPHICALNAMES.NAMES",
        format: "image/png",
        style: "normal",
        min_zoom: 6,
        max_zoom: 18,
        role: TileRole::Overlay,
        default_opacity: 1.0,
    },
    TileLayer {
        id: "overlay-forest",
        name: "IGN Forest Inventory (BD Forêt V2)",
        wmts_layer: "LANDCOVER.FORESTINVENTORY.V2",
        format: "image/png",
        style: "normal",
        min_zoom: 6,
        max_zoom: 16,
        role: TileRole::Overlay,
        default_opacity: 0.7,
    },
];

/// Looks up any WMTS tile layer (basemap or overlay) by command/catalog id.
pub fn find_tile_layer(id: &str) -> Option<&'static TileLayer> {
    BASEMAPS.iter().chain(OVERLAYS.iter()).find(|l| l.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_private_or_scan_layers_are_included() {
        for layer in BASEMAPS.iter().chain(OVERLAYS.iter()) {
            let upper = layer.wmts_layer.to_ascii_uppercase();
            assert!(
                !upper.contains("SCAN"),
                "restricted SCAN layer found: {upper}"
            );
            assert!(!layer.tile_url().contains("/private/"));
            assert!(layer.min_zoom <= layer.max_zoom);
            assert!(
                layer
                    .tile_url()
                    .contains("TILEMATRIX={z}&TILEROW={y}&TILECOL={x}")
            );
        }
    }

    #[test]
    fn basemaps_share_id_and_replace_by_default() {
        for bm in BASEMAPS {
            let params = bm.add_tiles_params(None, false);
            assert_eq!(params["id"], BASEMAP_ID);
            assert_eq!(params["overlay"], false);
            assert_eq!(params["replace"], true);
            assert_eq!(params["attribution"], ATTRIBUTION);
        }
    }

    #[test]
    fn overlays_have_unique_prefixed_ids_and_stack() {
        let mut seen = std::collections::HashSet::new();
        for ov in OVERLAYS {
            let cid = ov.catalog_id();
            assert!(cid.starts_with(OVERLAY_ID_PREFIX));
            assert!(seen.insert(cid));
            let params = ov.add_tiles_params(None, false);
            assert_eq!(params["overlay"], true);
            assert_eq!(params["replace"], false);
        }
    }
}
