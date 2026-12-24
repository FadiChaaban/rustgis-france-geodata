//! Curated French city and landmark extent presets for one-click navigation.

/// A named geographic extent in WGS84 degrees `[west, south, east, north]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacePreset {
    pub id: &'static str,
    pub name: &'static str,
    pub extent: [f64; 4],
}

/// Curated French landmarks and cities (WGS84 `[west, south, east, north]`).
pub const PRESETS: &[PlacePreset] = &[
    PlacePreset {
        id: "place-paris",
        name: "Paris — Eiffel Tower",
        extent: [2.2850, 48.8505, 2.3095, 48.8645],
    },
    PlacePreset {
        id: "place-lyon",
        name: "Lyon — Confluence",
        extent: [4.8080, 45.7300, 4.8320, 45.7480],
    },
    PlacePreset {
        id: "place-bordeaux",
        name: "Bordeaux — Place de la Bourse",
        extent: [-0.5800, 44.8350, -0.5580, 44.8490],
    },
    PlacePreset {
        id: "place-marseille",
        name: "Marseille — Old Port",
        extent: [5.3580, 43.2880, 5.3820, 43.3020],
    },
    PlacePreset {
        id: "place-mont-saint-michel",
        name: "Mont-Saint-Michel",
        extent: [-1.5220, 48.6280, -1.5000, 48.6420],
    },
    PlacePreset {
        id: "place-france",
        name: "Metropolitan France",
        extent: [-5.2000, 41.3000, 9.6000, 51.1000],
    },
];

/// Looks up a place preset by its command id.
pub fn find(id: &str) -> Option<&'static PlacePreset> {
    PRESETS.iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_presets_have_valid_wgs84_extents() {
        for preset in PRESETS {
            let [w, s, e, n] = preset.extent;
            assert!(w < e, "{} west must be < east", preset.id);
            assert!(s < n, "{} south must be < north", preset.id);
            assert!((-180.0..=180.0).contains(&w) && (-180.0..=180.0).contains(&e));
            assert!((-90.0..=90.0).contains(&s) && (-90.0..=90.0).contains(&n));
            assert_eq!(find(preset.id).map(|p| p.id), Some(preset.id));
        }
    }

    #[test]
    fn unknown_preset_returns_none() {
        assert!(find("place-atlantis").is_none());
    }
}
