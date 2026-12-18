# BioSkiff v0.62

BioSkiff v0.62 是一个按模块组织的生物信息学工具箱。首页先选择四个模块，模块页展示工具卡片，点开具体卡片后才进入独立操作界面。主界面默认中文，右上角可以切换英文。

## 在 Windows 运行

1. 将压缩包解压到新目录，例如 `E:\BioSkiff_v0.62`。如果上一版仍在运行，先在原命令行窗口按 Ctrl+C。
2. 双击 `run_windows.cmd`，或在项目目录运行 `trunk serve --address 127.0.0.1 --port 18080 --open`。首次构建需要一些时间。
3. 在首页点击四象限图中的模块，进入模块目录后先浏览卡片，再点击具体工具。页面上方的面包屑可以返回模块目录或首页。
4. 如果只想快速试用，双击 `offline/BioSkiff_v0.62.html`。这是内嵌资源的独立版本，不需要安装 Rust。项目根目录的 `index.html` 是 Trunk 入口，直接双击它不会加载 Rust 应用。

## 功能目录

| 模块 | 工具数 | 主要功能 |
| --- | ---: | --- |
| 序列处理 | 11 | FASTA 统计、FASTQ 质量、蛋白质统计、反向、互补、DNA/RNA 转换、DNA/RNA 翻译 |
| 数据整理与预处理 | 12 | 表格预览、缺失行处理、去重、转置、Log、平方根、反正弦平方根、Z-score、Min-Max、均值填补 |
| 数据分析 | 5 | 描述性统计、Welch t 检验、Pearson 相关、单因素方差分析、均值 95% 置信区间 |
| 科研可视化 | 4 | 柱状图、折线图、散点图、自动分箱直方图，均可导出 SVG |

合计 32 个工具。首页搜索支持中英文关键词，输入关键词后可点击结果或按 Enter 进入第一项。工具均使用独立 hash 地址，例如 `#/analysis/ci` 和 `#/visualization/histogram`。

## v0.62 的更新

- 首页四象限总览改为 `assets/overview.svg`，用轻量矢量资源替换原 PNG。图形可以随页面缩放，加载资源约 17 KB。
- 增加 DNA/RNA 翻译、数值列均值填补、均值 95% 置信区间和自动分箱直方图。
- 继续保留卡片式模块目录和单工具工作区。每个功能有独立入口、示例数据和下载按钮。
- Rust 核心和离线 JavaScript 版本同步实现新增功能。数据默认只在当前浏览器内处理。

## 数据和结果

- 工具首次打开时载入示例数据。可以粘贴文本，也可以通过导入按钮读取本地文件。输入不会由 BioSkiff 主动上传。
- FASTQ 使用 Phred+33。CSV 和 TSV 首行为列名，表格预览只显示前 8 行，下载结果包含全部行。
- DNA 翻译固定读取框 1，末尾不足一个密码子的部分会忽略，未知密码子显示为 `X`。
- 均值填补只处理选定数值列的空白单元格。置信区间使用样本标准误和双侧 95% t 临界值。直方图根据样本量自动选择 3–12 个分箱。
- 切换工具、刷新或关闭页面会重置输入和结果。重要结果请先下载。

## 开发和构建

开发环境需要 Rust stable、`wasm32-unknown-unknown` 目标、Trunk 和 Windows 对应的 MSVC 构建工具。

```cmd
rustup target add wasm32-unknown-unknown
cargo check --target wasm32-unknown-unknown
cargo test
trunk serve --address 127.0.0.1 --port 18080 --open
```

- `check_windows.cmd` 会依次执行编译检查、单元测试、开发构建和资源检查。
- `build_release.cmd` 生成 `dist`，部署时保留完整目录结构。GitHub Pages 流程位于 `.github/workflows/deploy-pages.yml`。
- 本次打包环境没有 Rust 和 Trunk，所以这里完成了源码静态核对、SVG/XML 检查、JavaScript 语法检查和离线资源打包，未在该环境执行 `cargo test` 或 `trunk build`。在 Windows 开发环境运行 `check_windows.cmd` 可完成最终编译验证。
