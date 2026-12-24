# France Open Data — RustGIS WebAssembly Plugin (`france-geodata`)

[![RustGIS Registry](https://img.shields.io/badge/RustGIS%20Registry-Published%20(PR%20%23155)-2ea44f)](https://plugins.rustgis.app)
[![CI](https://github.com/FadiChaaban/rustgis-france-geodata/actions/workflows/ci.yml/badge.svg)](https://github.com/FadiChaaban/rustgis-france-geodata/actions/workflows/ci.yml)
[![Target: wasm32-unknown-unknown](https://img.shields.io/badge/target-wasm32--unknown--unknown-654FF0?logo=webassembly)](https://webassembly.org/)
[![Code License: MIT](https://img.shields.io/badge/code%20license-MIT-blue.svg)](LICENSE)
[![Data License: Etalab 2.0](https://img.shields.io/badge/data%20license-Etalab%202.0-green.svg)](https://www.etalab.gouv.fr/licence-ouverte-open-licence/)
[![RustGIS Web](https://img.shields.io/badge/RustGIS-web.rustgis.app-orange)](https://web.rustgis.app)

> **Données Ouvertes France** (`i18n.fr`) — A sandboxed, zero-API-key **Rust/WebAssembly** plugin (`.rgplugin`) bringing France's official **IGN Géoplateforme** open geospatial infrastructure (WMTS basemaps, stackable overlays, guarded WFS GeoJSON vector layers, landmark presets, and a pure-WASM parcel area summary tool) to [RustGIS Web](https://web.rustgis.app), Desktop, and CLI.

> [!TIP]
> **Now officially listed in the [RustGIS Plugin Registry](https://plugins.rustgis.app)** (merged via [`opengeos/rustgis-plugins` PR #155](https://github.com/opengeos/rustgis-plugins/pull/155)) — install it in one click from **`Plugins › Plugin Manager › Browse`** inside [web.rustgis.app](https://web.rustgis.app)

> [!NOTE]
> **Disclaimer:** Unofficial community plugin; not created, maintained, or endorsed by IGN (Institut national de l'information géographique et forestière) or the French government. All included datasets are public, keyless, and published under **Licence Ouverte Etalab 2.0** (`© IGN - Géoplateforme`). Restricted/non-free layers (such as `SCAN 25®`, `SCAN 100®`, `SCAN OACI`, or `/private/` endpoints) are strictly excluded.

---

## Architecture

The plugin compiles to a pure, stateless `wasm32-unknown-unknown` binary with **zero WASI**, **zero JavaScript glue**, and **zero direct HTTP calls inside WASM**. It imports only `rustgis::{call, result, log}` and requests only the minimal `["edit", "network"]` permissions.

```mermaid
flowchart LR
    subgraph IGN["IGN Géoplateforme (Etalab 2.0, CORS *)"]
        WMTS["WMTS (TILEMATRIXSET=PM)<br/>https://data.geopf.fr/wmts"]
        WFS["WFS 2.0.0 GeoJSON<br/>https://data.geopf.fr/wfs/ows"]
    end

    subgraph Host["RustGIS Host (web.rustgis.app / Desktop / CLI)"]
        TILES["map.addTiles / map.removeTiles"]
        URL["layer.addUrl (CORS + pending)"]
        UI["France Ribbon Tab & Side Panel<br/>(Tree, Box Pick AOI, Choice, Status)"]
        GP["Geoprocessing Pane"]
    end

    subgraph WASM["Sandboxed Plugin (france-geodata.rgplugin)"]
        MOD["plugin.wasm<br/>Imports ONLY rustgis::{call, result, log}"]
        GUARD["WFS BBox Validator & Area Guard"]
        CALC["Pure-WASM Geodesic Area Engine"]
    end

    UI <-->|"JSON over linear memory (ABI v1)"| MOD
    GP <-->|"GeoJSON FeatureCollection"| CALC
    MOD --> GUARD
    MOD -->|"host::run('map.addTiles')"| TILES
    GUARD -->|"host::run('layer.addUrl')"| URL
    TILES <-->|"HTTP GET tiles"| WMTS
    URL <-->|"HTTP GET GeoJSON (bounded bbox & count)"| WFS
```

---

## Features

- **Dedicated `France` Ribbon Tab**: Organized into 5 ergonomic groups (`Panel`, `Basemaps`, `Overlays`, `Vector (WFS)`, `Places`).
- **Interactive Side Panel (`France Open Data`)**:
  - Searchable catalog tree (`Basemaps`, `Overlays`, `Vector Data (WFS)`, `Places`)
  - **Pick AOI on map** (`shape: "box"`) to draw a bounding box directly on France for WFS vector downloads
  - **Max WFS features** selector (`100` / `500` / `1,000`)
  - Live status display with AOI area in km² and `© IGN - Géoplateforme (Etalab 2.0)` attribution
- **WFS Guardrails**: Every WFS request enforces `service=WFS&version=2.0.0&request=GetFeature&outputFormat=application/json&srsName=EPSG:4326`, explicit `CRS84` (`lon,lat`) bbox ordering, per-layer maximum area checks, and a strict feature cap (`<= 1,000`, well below Géoplateforme's 5,000 limit). Oversized boxes are politely rejected with a localized error notification.
- **Pure-WASM Geoprocessing Tool (`Parcel Area Summary`)**: Computes geodesic-approximated area statistics (m² and hectares) for any polygon layer (e.g., fetched IGN Cadastral Parcels or BD TOPO buildings), optionally grouped by an attribute field (`section`, `nom_com`, `usage_1`), and outputs a summary table + extent polygon layer with zero network calls.
- **Full Bilingual Support (`en` / `fr`)**: Complete French translations in `plugin.json` (`i18n.fr`) for UI chrome and dynamic runtime messages via `req.tr(...)`.

---

## Verified French Open Data Catalog

All layers below were live-verified against `https://data.geopf.fr` (`HTTP 200`, `Access-Control-Allow-Origin: *`, Licence Ouverte Etalab 2.0).

### 1. WMTS Basemaps (`overlay: false`, `replace: true`)

| Command ID | Display Name | IGN WMTS Layer (`TILEMATRIXSET=PM`) | Format | Style | Zoom |
|---|---|---|---|---|---|
| `plan-ign` | Plan IGN v2 | `GEOGRAPHICALGRIDSYSTEMS.PLANIGNV2` | `image/png` | `normal` | 0–19 |
| `orthophotos` | IGN Aerial Orthophotos | `ORTHOIMAGERY.ORTHOPHOTOS` | `image/jpeg` | `normal` | 0–19 |
| `bd-ortho-20cm` | IGN BD ORTHO 20 cm | `HR.ORTHOIMAGERY.ORTHOPHOTOS` | `image/jpeg` | `normal` | 6–19 |
| `bd-ortho-irc` | IGN BD ORTHO Infrared (IRC) | `ORTHOIMAGERY.ORTHOPHOTOS.IRC` | `image/jpeg` | `normal` | 6–19 |

### 2. WMTS Stackable Overlays (`overlay: true`, `replace: false`)

| Command ID | Display Name | IGN WMTS Layer (`TILEMATRIXSET=PM`) | Format | Style | Zoom |
|---|---|---|---|---|---|
| `overlay-cadastre` | IGN Cadastral Parcels | `CADASTRALPARCELS.PARCELLAIRE_EXPRESS` | `image/png` | `normal` | 0–19 |
| `overlay-admin` | IGN Administrative Boundaries | `LIMITES_ADMINISTRATIVES_EXPRESS.LATEST` | `image/png` | `normal` | 6–16 |
| `overlay-hillshade` | IGN Relief Hillshade | `ELEVATION.ELEVATIONGRIDCOVERAGE.SHADOW` | `image/png` | `estompage_grayscale` | 0–15 |
| `overlay-hydro` | IGN Hydrography | `HYDROGRAPHY.HYDROGRAPHY` | `image/png` | `normal` | 6–18 |
| `overlay-roads` | IGN Road Network | `TRANSPORTNETWORKS.ROADS` | `image/png` | `normal` | 6–18 |
| `overlay-railways` | IGN Railways | `TRANSPORTNETWORKS.RAILWAYS` | `image/png` | `normal` | 6–18 |
| `overlay-names` | IGN Place Names | `GEOGRAPHICALNAMES.NAMES` | `image/png` | `normal` | 6–18 |
| `overlay-forest` | IGN Forest Inventory (BD Forêt V2) | `LANDCOVER.FORESTINVENTORY.V2` | `image/png` | `normal` | 6–16 |

### 3. WFS 2.0.0 Vector Layers (GeoJSON via `layer.addUrl`)

| Command ID | Display Name | IGN WFS `typeNames` | Geometry | Max Area Guard |
|---|---|---|---|---|
| `wfs-parcels` | IGN Cadastral Parcels (WFS) | `CADASTRALPARCELS.PARCELLAIRE_EXPRESS:parcelle` | MultiPolygon | 12 km² |
| `wfs-buildings` | IGN Buildings BD TOPO (WFS) | `BDTOPO_V3:batiment` | MultiPolygon | 12 km² |
| `wfs-waterways` | IGN Waterways BD TOPO (WFS) | `BDTOPO_V3:cours_d_eau` | MultiLineString | 250 km² |
| `wfs-communes` | IGN Communes BD TOPO (WFS) | `BDTOPO_V3:commune` | MultiPolygon | 5,000 km² |
| `wfs-zoning` | GPU Urban Zoning (WFS) | `wfs_du:zone_urba` | MultiPolygon | 100 km² |

### 4. Place Presets & Pure-WASM Tools

- **One-click zoom presets:** Paris — Eiffel Tower (`place-paris`), Lyon — Confluence (`place-lyon`), Bordeaux — Place de la Bourse (`place-bordeaux`), Marseille — Old Port (`place-marseille`), Mont-Saint-Michel (`place-mont-saint-michel`), Metropolitan France (`place-france`).
- **Geoprocessing tool:** `parcel-summary` (*Parcel Area Summary*) — pure-WASM geodesic area summary table + analysis extent polygon layer.

---

## Technical Notes: WMS, Geocoding & Optional Services

- **Why WMTS (`PM`) instead of WMS (`wms-r/wms`)?** IGN's raster WMS endpoint (`https://data.geopf.fr/wms-r/wms`) supports on-the-fly reprojection and custom styling, whereas WMTS with `TILEMATRIXSET=PM` (Web Mercator) serves pre-rendered 256×256 cached tiles directly via standard `{z}/{y}/{x}` templates for instant panning and zooming in `web.rustgis.app`.
- **Optional Future Services (Roadmap):**
  - **IGN Géoplateforme Geocoding (`https://data.geopf.fr/geocodage/search/`):** Returns GeoJSON FeatureCollections of French addresses (BAN); because WASM plugins cannot perform direct `fetch()` calls, address search can be wired via a form + `layer.addUrl` in a future minor release.
  - **Géorisques Natural Hazards (`https://georisques.gouv.fr/services`):** Intentionally kept out of the core dependency path because Géorisques periodically undergoes scheduled maintenance outages; the core plugin relies exclusively on high-availability `data.geopf.fr` endpoints.

---

## Screenshots

### Dedicated `France` Ribbon Tab & Interactive Side Panel
![France ribbon tab and interactive France Open Data side panel](docs/screenshots/ribbon-and-panel.PNG)

### Paris — BD ORTHO 20 cm + Parcellaire Express (WFS) & Area Summary
![BD ORTHO 20 cm with Parcellaire Express WFS vector parcels and Parcel Area Summary table](docs/screenshots/paris-cadastre-wfs.PNG)

---

## Installation

### In RustGIS Web (`https://web.rustgis.app`) & Desktop *(Recommended)*

1. Open **`Plugins › Plugin Manager › Browse`**.
2. Search for **`France Open Data`** (`france-geodata`).
3. Click **Install**, confirm the minimal `edit` and `network` permissions, and open the **`France`** tab!

*(Alternatively, download `france-geodata-0.1.0.rgplugin` from [GitHub Releases](../../releases) and install it via `Plugins › Plugin Manager › Settings › Install From File…`.)*


### In RustGIS CLI

```bash
rustgis-cli plugins get france-geodata
rustgis-cli run --sample --cmd 'plugin:france-geodata/place-paris' --cmd 'plugin:france-geodata/plan-ign'
```

### Build from Source

Requires Rust (stable + `wasm32-unknown-unknown`) and Python 3.11+:

```bash
rustup target add wasm32-unknown-unknown
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
python scripts/package.py
python scripts/smoke.py
```

---

## License & Attribution

- **Plugin Source Code:** [MIT License](LICENSE)
- **Geospatial Data:** [Licence Ouverte Etalab 2.0](https://www.etalab.gouv.fr/licence-ouverte-open-licence/) — `© IGN - Géoplateforme`
