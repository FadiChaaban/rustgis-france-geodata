//! WFS 2.0.0 GeoJSON URL builder, AOI bounding-box validation, and area guardrails
//! for IGN Géoplateforme (`https://data.geopf.fr/wfs/ows`).

use rustgis_plugin::{Request, Value};

/// Official keyless IGN Géoplateforme WFS 2.0.0 endpoint.
pub const WFS_BASE_URL: &str = "https://data.geopf.fr/wfs/ows";

/// Hard upper bound for WFS `count` parameter (Géoplateforme caps at 5,000;
/// we cap at 1,000 for responsive web-app rendering).
pub const MAX_WFS_LIMIT: u32 = 1_000;

/// Default WFS `count` when no limit is chosen.
pub const DEFAULT_WFS_LIMIT: u32 = 500;

/// Validated WGS84 bounding box `[west, south, east, north]` in decimal degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bbox {
    pub west: f64,
    pub south: f64,
    pub east: f64,
    pub north: f64,
}

impl Bbox {
    /// Validates and constructs a `Bbox` from `[west, south, east, north]`.
    pub fn from_array(coords: [f64; 4]) -> Result<Self, BboxError> {
        let [west, south, east, north] = coords;
        if !west.is_finite() || !south.is_finite() || !east.is_finite() || !north.is_finite() {
            return Err(BboxError::NonFinite);
        }
        if !(-180.0..=180.0).contains(&west)
            || !(-180.0..=180.0).contains(&east)
            || !(-90.0..=90.0).contains(&south)
            || !(-90.0..=90.0).contains(&north)
        {
            return Err(BboxError::OutOfRange);
        }
        if west >= east || south >= north {
            return Err(BboxError::EmptyOrInverted);
        }
        Ok(Self {
            west,
            south,
            east,
            north,
        })
    }

    /// Approximate geodesic area of the bounding box in square kilometres.
    pub fn area_km2(&self) -> f64 {
        let mid_lat_rad = ((self.south + self.north) * 0.5).to_radians();
        let km_per_deg_lat = 111.32;
        let km_per_deg_lon = (111.32 * mid_lat_rad.cos()).max(0.01);
        let width_km = (self.east - self.west) * km_per_deg_lon;
        let height_km = (self.north - self.south) * km_per_deg_lat;
        width_km * height_km
    }

    /// Formats the bbox for WFS 2.0.0 with explicit `CRS84` (lon, lat) axis order.
    pub fn to_wfs_crs84(&self) -> String {
        format!(
            "{:.6},{:.6},{:.6},{:.6},urn:ogc:def:crs:OGC:1.3:CRS84",
            self.west, self.south, self.east, self.north
        )
    }

    /// Short human-readable summary of the bounding box dimensions.
    pub fn summary(&self) -> String {
        format!(
            "[{:.4}, {:.4}, {:.4}, {:.4}] (~{:.2} km²)",
            self.west,
            self.south,
            self.east,
            self.north,
            self.area_km2()
        )
    }
}

/// Errors returned when validating a bounding box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BboxError {
    NonFinite,
    OutOfRange,
    EmptyOrInverted,
}

/// Metadata for a curated IGN Géoplateforme WFS vector layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WfsLayer {
    pub id: &'static str,
    pub name: &'static str,
    pub type_name: &'static str,
    pub max_area_km2: f64,
    pub default_limit: u32,
}

/// Verified public WFS vector layers on `https://data.geopf.fr/wfs/ows` (Etalab 2.0, CORS `*`).
pub const WFS_LAYERS: &[WfsLayer] = &[
    WfsLayer {
        id: "wfs-parcels",
        name: "IGN Cadastral Parcels (WFS)",
        type_name: "CADASTRALPARCELS.PARCELLAIRE_EXPRESS:parcelle",
        max_area_km2: 12.0,
        default_limit: 500,
    },
    WfsLayer {
        id: "wfs-buildings",
        name: "IGN Buildings BD TOPO (WFS)",
        type_name: "BDTOPO_V3:batiment",
        max_area_km2: 12.0,
        default_limit: 500,
    },
    WfsLayer {
        id: "wfs-waterways",
        name: "IGN Waterways BD TOPO (WFS)",
        type_name: "BDTOPO_V3:cours_d_eau",
        max_area_km2: 250.0,
        default_limit: 500,
    },
    WfsLayer {
        id: "wfs-communes",
        name: "IGN Communes BD TOPO (WFS)",
        type_name: "BDTOPO_V3:commune",
        max_area_km2: 5_000.0,
        default_limit: 100,
    },
    WfsLayer {
        id: "wfs-zoning",
        name: "GPU Urban Zoning (WFS)",
        type_name: "wfs_du:zone_urba",
        max_area_km2: 100.0,
        default_limit: 500,
    },
];

/// Finds a WFS layer definition by command/catalog id.
pub fn find(id: &str) -> Option<&'static WfsLayer> {
    WFS_LAYERS.iter().find(|l| l.id == id)
}

/// Extracts a 4-number `[west, south, east, north]` array from a JSON value.
pub fn parse_bbox_value(v: &Value) -> Option<Bbox> {
    let arr = v.as_array()?;
    if arr.len() != 4 {
        return None;
    }
    let coords = [
        arr[0].as_f64()?,
        arr[1].as_f64()?,
        arr[2].as_f64()?,
        arr[3].as_f64()?,
    ];
    Bbox::from_array(coords).ok()
}

/// Reads the picked AOI box from the panel's `aoi` pick widget (`{"bbox": [w, s, e, n], ...}`).
pub fn panel_aoi_bbox(req: &Request) -> Option<Bbox> {
    let aoi = req.panel.get("aoi")?;
    if let Some(b) = aoi.get("bbox").and_then(parse_bbox_value) {
        return Some(b);
    }
    parse_bbox_value(aoi)
}

/// Estimates a viewport bounding box from `host.view` (`{"center": [lon, lat], "scale": f64}`).
///
/// Assumes an approximate 1000 px × 700 px map canvas at 96 DPI (~0.2646 mm/px).
pub fn bbox_from_view(view: &Value) -> Option<Bbox> {
    let center = view.get("center")?.as_array()?;
    if center.len() < 2 {
        return None;
    }
    let lon = center[0].as_f64()?;
    let lat = center[1].as_f64()?;
    let scale = view
        .get("scale")
        .and_then(Value::as_f64)
        .unwrap_or(50_000.0);
    if !lon.is_finite() || !lat.is_finite() || !scale.is_finite() || scale <= 0.0 {
        return None;
    }

    // Approximate ground half-extents in metres for a standard desktop/web viewport.
    let half_width_m = scale * 0.132;
    let half_height_m = scale * 0.092;

    let dlat = (half_height_m / 111_320.0).clamp(0.0005, 10.0);
    let cos_lat = lat.to_radians().cos().abs().max(0.1);
    let dlon = (half_width_m / (111_320.0 * cos_lat)).clamp(0.0005, 15.0);

    let west = (lon - dlon).max(-180.0);
    let east = (lon + dlon).min(180.0);
    let south = (lat - dlat).max(-85.0);
    let north = (lat + dlat).min(85.0);
    Bbox::from_array([west, south, east, north]).ok()
}

/// Resolves the feature limit from command params, panel choice (`wfs-limit`), or layer default.
pub fn resolve_limit(req: &Request, default_limit: u32) -> u32 {
    let from_param = req
        .f64("limit")
        .filter(|v| *v >= 1.0)
        .map(|v| v.round() as u32);
    let from_panel = req
        .panel_str("wfs-limit")
        .and_then(|s| s.parse::<u32>().ok())
        .filter(|&v| v >= 1);
    from_param
        .or(from_panel)
        .unwrap_or(default_limit)
        .clamp(1, MAX_WFS_LIMIT)
}

/// Builds a strict WFS 2.0.0 GeoJSON `GetFeature` URL with `EPSG:4326` output,
/// explicit `CRS84` bbox, and bounded `count`.
pub fn build_get_feature_url(layer: &WfsLayer, bbox: Bbox, limit: u32) -> String {
    let count = limit.clamp(1, MAX_WFS_LIMIT);
    format!(
        "{WFS_BASE_URL}?service=WFS&version=2.0.0&request=GetFeature&typeNames={}&outputFormat=application/json&srsName=EPSG:4326&bbox={}&count={count}",
        layer.type_name,
        bbox.to_wfs_crs84()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustgis_plugin::json;

    #[test]
    fn validates_bbox_bounds_and_order() {
        let valid = Bbox::from_array([2.290, 48.855, 2.300, 48.862]).expect("valid Paris bbox");
        assert!(valid.area_km2() > 0.3 && valid.area_km2() < 1.0);

        assert_eq!(
            Bbox::from_array([2.300, 48.855, 2.290, 48.862]),
            Err(BboxError::EmptyOrInverted)
        );
        assert_eq!(
            Bbox::from_array([-190.0, 48.0, 2.0, 49.0]),
            Err(BboxError::OutOfRange)
        );
        assert_eq!(
            Bbox::from_array([f64::NAN, 48.0, 2.0, 49.0]),
            Err(BboxError::NonFinite)
        );
    }

    #[test]
    fn builds_strict_wfs_url_with_clamped_limit() {
        let layer = find("wfs-parcels").expect("wfs-parcels exists");
        let bbox = Bbox::from_array([2.29, 48.855, 2.30, 48.862]).expect("valid bbox");
        let url = build_get_feature_url(layer, bbox, 99_999);
        assert!(url.starts_with("https://data.geopf.fr/wfs/ows?"));
        assert!(url.contains("service=WFS&version=2.0.0&request=GetFeature"));
        assert!(url.contains("typeNames=CADASTRALPARCELS.PARCELLAIRE_EXPRESS:parcelle"));
        assert!(url.contains("outputFormat=application/json"));
        assert!(url.contains("srsName=EPSG:4326"));
        assert!(url.contains("urn:ogc:def:crs:OGC:1.3:CRS84"));
        assert!(url.ends_with("&count=1000"));
    }

    #[test]
    fn estimates_bbox_from_host_view() {
        let view = json!({"center": [2.2945, 48.8584], "scale": 10000.0});
        let bbox = bbox_from_view(&view).expect("view bbox");
        assert!(bbox.west < 2.2945 && bbox.east > 2.2945);
        assert!(bbox.south < 48.8584 && bbox.north > 48.8584);
        assert!(bbox.area_km2() < 12.0);
    }
}
