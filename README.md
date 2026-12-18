# BioSkiff v0.62

[Windows instructions and Chinese documentation](README_zh.md)

BioSkiff v0.62 opens with a lightweight SVG overview. Select one of four modules, browse its tool cards, then open one dedicated workspace. The release contains 32 tools with independent hash routes. Inputs and results remain in browser memory and reset on navigation or refresh.

Run the Rust/Yew project with `run_windows.cmd` or `trunk serve --address 127.0.0.1 --port 18080 --open`. Open `offline/BioSkiff_v0.62.html` for an independent JavaScript edition with embedded assets. Use `check_windows.cmd` to check the Rust project and assets in a configured Windows environment.

The release adds DNA/RNA translation, mean imputation, a 95% mean confidence interval and an automatic histogram. The homepage artwork is `assets/overview.svg`, which replaces the large raster overview image.

See [architecture](ARCHITECTURE.md), [release checks](BUILD_FIXES.md) and [changes](CHANGELOG.md).
