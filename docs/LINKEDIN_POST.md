# LinkedIn Launch Post Draft

🚀 I just built **France Open Data (`france-geodata`)** — a sandboxed **Rust + WebAssembly** plugin for **RustGIS** (`web.rustgis.app`) bringing France's official **IGN Géoplateforme** open geospatial data straight into the browser, with zero API keys and zero backend server!

### What it does
- 🗺️ **WMTS Basemaps & Stackable Overlays:** Plan IGN v2, Aerial Orthophotos, BD ORTHO® 20 cm & Infrared (IRC), Parcellaire Express Cadastre, Relief Hillshade, Administrative Boundaries, Hydrography, Transport & Forest Inventory — all keyless under **Licence Ouverte Etalab 2.0**.
- 📐 **Guarded WFS 2.0.0 GeoJSON Vectors:** Draw an Area of Interest (AOI) box directly on the map and stream queryable Cadastral Parcels, BD TOPO® Buildings, Waterways, Communes, or GPU Urban Zoning polygons — protected by strict CRS84 bbox validation, per-layer area caps, and bounded feature limits.
- ⚡ **Pure-WASM Geoprocessing:** Includes a `Parcel Area Summary` tool compiled to `wasm32-unknown-unknown` that computes geodesic area statistics (m² & hectares) and summary tables directly inside the browser sandbox.
- 🌍 **Bilingual (`EN` / `FR`)** ribbon tab, searchable side panel, and runtime messages.

### Engineering highlights
- **Strict WebAssembly Sandbox (ABI v1):** Compiles to a tiny, stateless `cdylib` `.wasm` module importing *only* `rustgis::{call, result, log}` — no WASI, no JS glue, no direct HTTP inside WASM, and minimal `["edit", "network"]` host permissions.
- **Automated Quality & Registry CI:** `cargo fmt`, `cargo clippy`, unit tests, WASM import/export verification, reproducible `.rgplugin` packaging with SHA-256 checksums, and `rustgis-cli` smoke testing.

🔗 Repo: https://github.com/FadiChaaban/rustgis-france-geodata
🌐 Try RustGIS Web: https://web.rustgis.app

*(Unofficial community plugin; data © IGN - Géoplateforme, Etalab 2.0.)*

#Rust #WebAssembly #GIS #RustGIS #OpenData #France #OGC #WMTS #WFS #Geospatial
