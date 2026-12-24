//! Pure-WASM geoprocessing tools (zero network calls, 100% deterministic Rust).

use std::collections::BTreeMap;

use rustgis_plugin::{Request, ToolOutput, Value, geojson, json};

const EARTH_RADIUS_M: f64 = 6_371_008.8;
const METERS_PER_DEG_LAT: f64 = 111_319.490_793_273_58;

/// Running statistics for a group of polygon features.
#[derive(Clone, Debug)]
struct GroupStats {
    count: u64,
    total_area_m2: f64,
    min_area_m2: f64,
    max_area_m2: f64,
}

impl GroupStats {
    fn new(area_m2: f64) -> Self {
        Self {
            count: 1,
            total_area_m2: area_m2,
            min_area_m2: area_m2,
            max_area_m2: area_m2,
        }
    }

    fn push(&mut self, area_m2: f64) {
        self.count += 1;
        self.total_area_m2 += area_m2;
        if area_m2 < self.min_area_m2 {
            self.min_area_m2 = area_m2;
        }
        if area_m2 > self.max_area_m2 {
            self.max_area_m2 = area_m2;
        }
    }

    fn mean_area_m2(&self) -> f64 {
        if self.count == 0 {
            0.0
        } else {
            self.total_area_m2 / self.count as f64
        }
    }
}

/// Runs the `parcel-summary` pure-WASM geoprocessing tool.
///
/// Computes geodesic-approximated area statistics (m² and hectares) for a polygon layer
/// (e.g., IGN Cadastral Parcels or Buildings), optionally grouped by an attribute field,
/// and optionally outputs an analysis bounding-box polygon layer.
pub fn run_parcel_summary(req: &Request) -> Result<Value, String> {
    let features = req.features("input")?;
    let group_field = req
        .str("group_field")
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let include_bbox = req.bool("include_bbox").unwrap_or(true);

    let mut groups: BTreeMap<String, GroupStats> = BTreeMap::new();
    let mut all_positions: Vec<[f64; 2]> = Vec::new();
    let mut analyzed: u64 = 0;

    for feature in features {
        let geom = match feature.get("geometry") {
            Some(g) if !g.is_null() => g,
            _ => continue,
        };
        let area_m2 = geometry_area_m2(geom);
        let group_key = match group_field {
            Some(field) => property_as_label(feature.get("properties"), field),
            None => String::from("All features"),
        };

        groups
            .entry(group_key)
            .and_modify(|s| s.push(area_m2))
            .or_insert_with(|| GroupStats::new(area_m2));

        if include_bbox {
            all_positions.extend(geojson::positions(geom));
        }
        analyzed += 1;
    }

    let mut table_rows: Vec<Value> = Vec::with_capacity(groups.len());
    let mut grand_total_m2 = 0.0_f64;

    for (group_name, stats) in &groups {
        grand_total_m2 += stats.total_area_m2;
        table_rows.push(geojson::feature(
            Value::Null,
            json!({
                "group": group_name,
                "feature_count": stats.count,
                "total_area_m2": round2(stats.total_area_m2),
                "total_area_ha": round4(stats.total_area_m2 / 10_000.0),
                "mean_area_m2": round2(stats.mean_area_m2()),
                "min_area_m2": round2(stats.min_area_m2),
                "max_area_m2": round2(stats.max_area_m2)
            }),
        ));
    }

    let mut out = ToolOutput::new()
        .table("Parcel Summary", geojson::collection(table_rows))
        .message(format!(
            "Analyzed {analyzed} polygon feature(s) across {} group(s): total {:.4} ha ({:.1} m²).",
            groups.len(),
            grand_total_m2 / 10_000.0,
            grand_total_m2
        ));

    if include_bbox && let Some(b) = geojson::bbox(&all_positions) {
        let extent_poly =
            geojson::polygon(&[[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]]);
        let extent_feature = geojson::feature(
            extent_poly,
            json!({
                "feature_count": analyzed,
                "group_count": groups.len(),
                "total_area_m2": round2(grand_total_m2),
                "total_area_ha": round4(grand_total_m2 / 10_000.0),
                "west": round6(b[0]),
                "south": round6(b[1]),
                "east": round6(b[2]),
                "north": round6(b[3])
            }),
        );
        out = out.layer("Analysis Extent", geojson::collection(vec![extent_feature]));
    }

    Ok(out.into())
}

fn property_as_label(properties: Option<&Value>, field: &str) -> String {
    match properties.and_then(|p| p.get(field)) {
        Some(Value::String(s)) if !s.trim().is_empty() => s.trim().to_string(),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Bool(b)) => b.to_string(),
        _ => String::from("(missing)"),
    }
}

/// Computes the approximate geodesic area (m²) of a GeoJSON Polygon, MultiPolygon,
/// or GeometryCollection in WGS84 degrees.
pub fn geometry_area_m2(geom: &Value) -> f64 {
    let Some(gtype) = geom.get("type").and_then(Value::as_str) else {
        return 0.0;
    };
    match gtype {
        "Polygon" => geom
            .get("coordinates")
            .and_then(Value::as_array)
            .map(|rings| polygon_rings_area_m2(rings))
            .unwrap_or(0.0),
        "MultiPolygon" => geom
            .get("coordinates")
            .and_then(Value::as_array)
            .map(|polys| {
                polys
                    .iter()
                    .filter_map(Value::as_array)
                    .map(|rings| polygon_rings_area_m2(rings))
                    .sum()
            })
            .unwrap_or(0.0),
        "GeometryCollection" => geom
            .get("geometries")
            .and_then(Value::as_array)
            .map(|gs| gs.iter().map(geometry_area_m2).sum())
            .unwrap_or(0.0),
        _ => 0.0,
    }
}

fn polygon_rings_area_m2(rings: &[Value]) -> f64 {
    let mut iter = rings.iter();
    let Some(outer) = iter.next().and_then(Value::as_array) else {
        return 0.0;
    };
    let outer_area = ring_area_m2(outer);
    let holes_area: f64 = iter
        .filter_map(Value::as_array)
        .map(|hole| ring_area_m2(hole))
        .sum();
    (outer_area - holes_area).max(0.0)
}

/// Approximate geodesic area of a single GeoJSON linear ring `[ [lon, lat], ... ]` in m².
///
/// Uses the standard spherical-excess polygon area formula (Chamberlain & Duquette)
/// when coordinates look like WGS84 degrees (`|lon| <= 180, |lat| <= 90`), and falls back
/// to planar shoelace (assuming metres) if coordinates are in a projected CRS.
pub fn ring_area_m2(ring: &[Value]) -> f64 {
    let pts: Vec<[f64; 2]> = ring
        .iter()
        .filter_map(|p| {
            let a = p.as_array()?;
            let x = a.first()?.as_f64()?;
            let y = a.get(1)?.as_f64()?;
            (x.is_finite() && y.is_finite()).then_some([x, y])
        })
        .collect();
    if pts.len() < 3 {
        return 0.0;
    }

    let is_geographic = pts
        .iter()
        .all(|[x, y]| (-180.0..=180.0).contains(x) && (-90.0..=90.0).contains(y));

    if is_geographic {
        spherical_ring_area_m2(&pts)
    } else {
        planar_ring_area(&pts)
    }
}

fn spherical_ring_area_m2(pts: &[[f64; 2]]) -> f64 {
    // For small cadastral parcels (< 1°), local equirectangular projection around the ring's
    // centroid latitude avoids catastrophic cancellation in trig functions while staying
    // accurate to < 0.01% across France.
    let n = pts.len();
    let mean_lat = pts.iter().map(|p| p[1]).sum::<f64>() / n as f64;
    let span_lat = pts
        .iter()
        .map(|p| (p[1] - mean_lat).abs())
        .fold(0.0_f64, f64::max);

    if span_lat < 1.0 {
        let cos_lat = mean_lat.to_radians().cos();
        let origin_lon = pts[0][0];
        let origin_lat = pts[0][1];
        let mut sum = 0.0_f64;
        for i in 0..n {
            let p1 = pts[i];
            let p2 = pts[(i + 1) % n];
            let x1 = (p1[0] - origin_lon) * METERS_PER_DEG_LAT * cos_lat;
            let y1 = (p1[1] - origin_lat) * METERS_PER_DEG_LAT;
            let x2 = (p2[0] - origin_lon) * METERS_PER_DEG_LAT * cos_lat;
            let y2 = (p2[1] - origin_lat) * METERS_PER_DEG_LAT;
            sum += x1 * y2 - x2 * y1;
        }
        return (sum * 0.5).abs();
    }

    // Larger polygons (e.g., countries): Chamberlain & Duquette spherical excess formula.
    let mut total = 0.0_f64;
    for i in 0..n {
        let p1 = pts[i];
        let p2 = pts[(i + 1) % n];
        let lon1 = p1[0].to_radians();
        let lat1 = p1[1].to_radians();
        let lon2 = p2[0].to_radians();
        let lat2 = p2[1].to_radians();
        total += (lon2 - lon1) * (2.0 + lat1.sin() + lat2.sin());
    }
    (total * EARTH_RADIUS_M * EARTH_RADIUS_M * 0.5).abs()
}

fn planar_ring_area(pts: &[[f64; 2]]) -> f64 {
    let n = pts.len();
    let mut sum = 0.0_f64;
    for i in 0..n {
        let p1 = pts[i];
        let p2 = pts[(i + 1) % n];
        sum += p1[0] * p2[1] - p2[0] * p1[1];
    }
    (sum * 0.5).abs()
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn round4(v: f64) -> f64 {
    (v * 10_000.0).round() / 10_000.0
}

fn round6(v: f64) -> f64 {
    (v * 1_000_000.0).round() / 1_000_000.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_small_paris_parcel_area_accurately() {
        // ~100 m × 100 m parcel near Paris (48.858° N): 0.0009° lat ≈ 100.19 m,
        // 0.001367° lon * cos(48.858°) ≈ 100.15 m => ~10,034 m² (≈ 1 ha)
        let poly = geojson::polygon(&[
            [2.2940, 48.8580],
            [2.295367, 48.8580],
            [2.295367, 48.8589],
            [2.2940, 48.8589],
        ]);
        let area = geometry_area_m2(&poly);
        assert!(
            (9_900.0..=10_200.0).contains(&area),
            "expected ~10,000 m², got {area}"
        );
    }

    #[test]
    fn subtracts_polygon_hole_area() {
        let outer = vec![
            json!([0.0, 0.0]),
            json!([100.0, 0.0]),
            json!([100.0, 100.0]),
            json!([0.0, 100.0]),
            json!([0.0, 0.0]),
        ];
        let hole = vec![
            json!([25.0, 25.0]),
            json!([75.0, 25.0]),
            json!([75.0, 75.0]),
            json!([25.0, 75.0]),
            json!([25.0, 25.0]),
        ];
        // Planar fallback (>180) for exact verification:
        let projected = json!({
            "type": "Polygon",
            "coordinates": [
                [[1000.0, 1000.0], [1100.0, 1000.0], [1100.0, 1100.0], [1000.0, 1100.0], [1000.0, 1000.0]],
                [[1025.0, 1025.0], [1075.0, 1025.0], [1075.0, 1075.0], [1025.0, 1075.0], [1025.0, 1025.0]]
            ]
        });
        assert!((geometry_area_m2(&projected) - 7_500.0).abs() < 1e-6);
        let _ = (outer, hole);
    }
}
