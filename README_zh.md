# BioSkiff v0.6

本版从 BioRust v0.5.0 fix1 继续开发，保留 Rust、Yew、WebAssembly 和 Trunk。主界面默认使用中文，右上角可切换语言。

## 在 Windows 运行

1. 把整个压缩包解压到一个新目录，例如 `E:\BioSkiff_v0.6`。如果上一版仍在同一端口运行，先在原命令行窗口按 Ctrl+C。
2. 沿用上一版环境，双击 `run_windows.cmd`。首次构建需要一些时间，完成后会打开 <http://127.0.0.1:18080/>。运行期间请保留命令行窗口。
3. 在首页点击图中任一色块或内圈英文名称。进入模块后先浏览卡片，再点卡片进入一个具体工具。点页面上方的模块名称可返回目录。
4. 如果只想立即试用，双击 `offline/BioSkiff_v0.6.html`。这份独立文件内嵌了图、示例和 JavaScript 实现，无需安装 Rust。项目根目录的 `index.html` 是 Trunk 构建入口，直接双击它不会加载 Rust 应用。

## 功能目录

| 图中位置 | 模块 | 入口数 | 功能 |
| --- | --- | ---: | --- |
| 左上 | 序列处理 | 10 | FASTA 统计、FASTQ 质量、蛋白质、反向、DNA/RNA 互补与反向互补、DNA/RNA 互转 |
| 右上 | 数据整理与预处理 | 11 | 表格预览、删除缺失行、整行去重、转置、三种对数转换、平方根、反正弦平方根、Z-score、Min-Max |
| 左下 | 数据分析 | 4 | 描述性统计、Welch t 检验、Pearson 相关分析、单因素方差分析 |
| 右下 | 科研可视化 | 3 | 柱状图、折线图、散点图，均有独立设置和 SVG 导出 |

首页支持中英文搜索。输入关键词后，可点击匹配结果或按 Enter 进入第一项，Esc 清除搜索。手机端图下另有四个中文模块入口。

## 数据与结果

- 工具首次打开时使用示例。粘贴自己的数据，或在序列和表格工具中导入本地文本文件。网页不会主动将输入发送到服务器。
- FASTQ 使用 Phred+33 四行记录。蛋白质分子量为估算值。CSV 和 TSV 的首行为列名，去缺失行按空白单元格判断，数值转换追加新列。表格预览只展示前 8 行，下载包含全部结果。
- 单因素方差分析每组一行，例如 `Control: 1, 2, 3`。散点图接受数值横坐标，也可沿用分类标签。图形标签数与数值个数应一致。
- **切换工具、刷新或关闭页面会重置输入和结果。请先导出重要数据。** 链接只携带工具名称。浏览器后退可回到前一个页面。
- 地址示例为 `#/analysis` 和 `#/analysis/welch`。网页从静态目录加载时，刷新工具地址无需单独配置服务器重写规则。

## 开发和构建

与上一版相同，开发环境需要 Rust stable、wasm32-unknown-unknown 目标、Trunk 和 Windows 对应的 MSVC 构建工具。已有这些组件时可沿用原环境。

```cmd
rustup target add wasm32-unknown-unknown
cargo check --target wasm32-unknown-unknown
cargo test
trunk serve --address 127.0.0.1 --port 18080 --open
```

- 双击 `check_windows.cmd` 可依次进行编译检查、单元测试、开发构建和素材检查。
- 双击 `build_release.cmd` 生成正式版 `dist`，部署时保留全部文件及目录结构。GitHub Pages 构建流程见 `.github/workflows/deploy-pages.yml`。
- 本次交付环境缺少 Rust 和 Trunk。已在浏览器测试独立 HTML 版，Rust 源码尚未实际编译。两版使用相同的页面样式、原图、卡片和示例，算法代码各自独立。后续 Rust 开发请以 `src` 为准，Trunk 不会自动改写离线文件。
