# BioSkiff v0.62 verification

The v0.62 package uses Cargo version 0.6.2 and displays BioSkiff v0.62. The homepage overview is an SVG resource at `assets/overview.svg`. Trunk copies the complete `assets` directory into the build output, while the standalone edition embeds the same SVG and preview assets.

The catalog contains 32 tools across four modules. New paths are `#/sequence/translate`, `#/preparation/fill_missing`, `#/analysis/ci` and `#/visualization/histogram`. The release keeps independent module galleries and dedicated tool workspaces.

Static checks completed for this package include SVG/XML parsing, catalog count checks, JavaScript syntax checks for the portable core, plotting and UI files, preview asset coverage, embedded offline asset generation and a local route/tool smoke test. The old PNG overview is absent from the project.

Rust, Cargo and Trunk are unavailable in the packaging environment. The standalone JavaScript edition can be checked here, but that does not establish Rust build success. On Windows, run `check_windows.cmd` to execute `cargo check`, `cargo test`, `trunk build` and the asset checks.

## Homepage SVG layout fix

The SVG has been inspected in Inkscape and rendered in Chrome at a 1363 × 936 viewport. The four module panels and four ring segments share their visible outlines with the SVG link paths. Browser checks confirmed equal image and overlay rectangles, eight successful hit tests (one panel and one ring point per module), and no link at the center or in the vertical gap. Each module gallery was opened by clicking the illustration. The 32-tool portable smoke test still passes. The Rust/WASM application has not been compiled in this environment.
