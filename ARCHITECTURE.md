# BioSkiff v0.6

The production application uses Rust, Yew 0.21, WebAssembly and Trunk. A local file can be processed without an application server.

| Path | Responsibility |
| --- | --- |
| `src/main.rs` | Mount the application |
| `src/catalog.rs` | Bilingual module and tool catalog, image paths, search metadata and route parsing |
| `src/app.rs` | Home, SVG links over the original image, gallery, breadcrumbs and hash navigation |
| `src/modules/*/page.rs` | Render only the selected tool with an instance keyed by tool ID |
| `src/core/` | Sequence, table and statistics algorithms |
| `src/components/` | Local import, download and editable SVG output |
| `assets/overview.png` | Original 1448 × 1086 home artwork copied by Trunk |
| `assets/previews/` | Miniature diagrams for the 28 cards |
| `examples/` | Compile-time example data |
| `offline/` | Standalone JavaScript edition, independent of the Rust build |

## Navigation

The home address is `#/`. A module link such as `#/sequence` shows the catalog only. A tool link such as `#/sequence/fastq` mounts one operation. Invalid modules resolve to home and unknown tools in a valid module resolve to that catalog. Input data is never included in links.

The image and its SVG overlay share the original viewBox. The module path includes both the colored panel and the matching arc around the center. Keep the viewBox and paths aligned if the artwork changes.

## Adding a tool

Add a unique ID and translations to the catalog, include its preview, and implement the tool and tests in the corresponding module. Keep parsing and numerical code in the core layer. Update quick links, counts, test fixtures and the independent offline edition as appropriate.
