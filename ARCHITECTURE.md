# BioSkiff v0.62 架构说明

BioSkiff v0.62 采用 Rust、Yew、WebAssembly 和 Trunk 构建。网站的计算逻辑在浏览器中执行，输入数据不会由 BioSkiff 主动上传到远程服务器。

## 一、当前目录结构

```text
BioSkiff_v0.62/
├── Cargo.toml                         Rust 包、依赖和版本号
├── Trunk.toml                         WebAssembly 构建和静态资源复制
├── index.html                         Trunk 页面入口
├── style.css                          全局布局、卡片、移动端样式
│
├── src/
│   ├── main.rs                        挂载 Yew 应用
│   ├── app.rs                         首页、导航、图片映射、模块目录页
│   ├── catalog.rs                     模块、工具、中文名、英文名和 hash 路由
│   ├── i18n.rs                        中英文文本切换
│   │
│   ├── core/                          纯算法层，不依赖 Yew
│   │   ├── sequence.rs                FASTA、FASTQ、DNA/RNA、蛋白质和翻译算法
│   │   ├── table.rs                   CSV/TSV、清洗、转置、数值转换和缺失值填补
│   │   └── statistics.rs              描述统计、Welch、Pearson、ANOVA 和置信区间
│   │
│   ├── modules/                       功能页面层
│   │   ├── sequence_processing/page.rs
│   │   ├── data_preparation/page.rs
│   │   ├── data_analysis/page.rs
│   │   └── scientific_visualization/page.rs
│   │
│   └── components/                    跨模块复用组件
│       ├── file_upload.rs             本地文本文件导入
│       ├── download.rs                本地文件下载
│       └── chart.rs                   SVG 图形生成
│
├── assets/
│   ├── overview.svg                   首页四象限矢量图
│   ├── mark.svg                       BioSkiff 标志
│   ├── sequence.svg                   模块快捷入口图标
│   ├── preparation.svg
│   ├── analysis.svg
│   ├── visualization.svg
│   └── previews/                      每个工具的卡片预览图
│
├── examples/                          随项目编译的示例数据
├── offline/BioSkiff_v0.62.html        内嵌资源的独立离线版
├── run_windows.cmd                    Windows 本地开发启动
├── check_windows.cmd                  编译、测试和资源检查
├── build_release.cmd                  正式构建
└── .github/workflows/deploy-pages.yml GitHub Pages 自动构建
```

## 二、页面和算法的调用关系

每个工具使用独立 hash 地址。首页只负责选择模块，模块页只显示工具卡片，工具页再挂载一个具体操作。

```text
#/                         首页
#/sequence                 序列处理工具目录
#/sequence/translate       DNA 翻译操作页
#/preparation              数据预处理工具目录
#/preparation/fill_missing 缺失值均值填补页
#/analysis                 数据分析工具目录
#/analysis/ci              均值 95% 置信区间页
#/visualization            科研绘图工具目录
#/visualization/histogram  直方图操作页
```

一个工具通常经过以下流程。

```text
用户输入
  ↓
modules/<module>/page.rs
  ↓
core/<algorithm>.rs 或 components/chart.rs
  ↓
结果文本、表格或 SVG
  ↓
download.rs 下载到本地
```

`app.rs` 不应该放统计公式、序列解析或绘图算法。`page.rs` 负责界面状态、输入校验、调用函数和结果展示。`core` 负责可测试的纯计算。

## 三、四个模块的检查入口

| 模块 | 页面逻辑 | 核心算法 | v0.62 新增内容 |
| --- | --- | --- | --- |
| 序列处理 | `src/modules/sequence_processing/page.rs` | `src/core/sequence.rs` | DNA/RNA 翻译为蛋白质 |
| 数据整理与预处理 | `src/modules/data_preparation/page.rs` | `src/core/table.rs` | 数值列均值填补缺失值 |
| 数据分析 | `src/modules/data_analysis/page.rs` | `src/core/statistics.rs` | 均值 95% 置信区间 |
| 科研可视化 | `src/modules/scientific_visualization/page.rs` | `src/components/chart.rs` | 自动分箱直方图 |

逐项检查时，先看页面文件中的 `id` 分发，再看对应核心函数，最后运行同目录或同文件末尾的 `#[cfg(test)]` 测试。

### 序列处理

主要函数包括 `parse_fasta`、`summarize_fasta`、`summarize_fastq`、`summarize_protein_fasta`、`transform_fasta` 和 `translate_dna`。DNA 翻译使用标准遗传密码表，读取框固定为 frame 1，末尾不足一个密码子的部分会被忽略，未知密码子输出 `X`。

### 数据预处理

`parse_auto` 自动识别逗号或制表符，`transform_column` 实现 Log、平方根、反正弦平方根、Z-score 和 Min-Max。`fill_missing_numeric_mean` 只在选定列中处理空白单元格，均值来自该列已有的有限数值。

### 数据分析

`descriptive` 计算基础统计量，`welch_t_test`、`pearson_correlation` 和 `one_way_anova` 完成现有检验。`mean_confidence_interval` 使用样本标准误和双侧 95% t 临界值。当前临界值表覆盖 1–30 个自由度，较大样本使用 1.96 的正态近似。

### 科研可视化

`build_svg` 负责柱状图、折线图和散点图，直方图由 `build_histogram_svg` 自动选择 3–12 个分箱。所有图形以 SVG 字符串生成，用户可以下载后继续在 Illustrator、Inkscape 或其他矢量软件中编辑。

## 四、首页 SVG 资源

此前版本使用 PNG 作为首页背景图。v0.62 将四象限图重绘为 `assets/overview.svg`，同时保留 `app.rs` 中的透明 SVG 点击层。两者使用同一个 `1448 × 1086` viewBox 和宽高比，图片和点击路径可以一起缩放。SVG 修正版将四块底板和圆环按同一圆心 (724, 530) 计算，并通过 textPath 让标题沿圆弧排列。catalog.rs 的每个点击路径由对应底板与圆环两段轮廓组成；中央 Logo 和象限间的白色间隙不响应跳转。

首页资源的大小从约 1.6 MB 的 PNG 降到约 17 KB 的 SVG。SVG 由路径、矩形、文本、渐变和简单滤镜组成，页面不再等待大尺寸位图解码。

更换首页图时，需要同时检查以下内容。

- `assets/overview.svg` 的 viewBox 是否仍为 `0 0 1448 1086`
- `src/app.rs` 中的 `<img src="assets/overview.svg">`
- `catalog.rs` 中四个模块的 `path`
- 首页宽屏和手机端的覆盖层位置

## 五、推荐的长期拆分方案

v0.62 为了保持从 BioSkiff v0.6 平滑升级，算法文件仍按大模块集中保存。工具数量继续增加后，建议在 v0.7 逐步拆成以下结构。

```text
src/core/
├── sequence/
│   ├── mod.rs
│   ├── fasta.rs          解析、格式化和统计
│   ├── fastq.rs          Q20/Q30 和质量检查
│   ├── transform.rs      反向、互补和 DNA/RNA 转换
│   ├── translate.rs      密码子和阅读框
│   └── protein.rs        氨基酸组成和分子量
├── table/
│   ├── mod.rs
│   ├── parser.rs         CSV/TSV 引号和分隔符
│   ├── cleaning.rs       缺失值、去重和转置
│   └── transform.rs      数值转换
├── statistics/
│   ├── mod.rs
│   ├── descriptive.rs
│   ├── t_test.rs
│   ├── correlation.rs
│   ├── anova.rs
│   ├── confidence.rs
│   └── distributions.rs  Beta、Gamma 和临界值
└── visualization/
    ├── mod.rs
    ├── axes.rs
    ├── bar.rs
    ├── line.rs
    ├── scatter.rs
    └── histogram.rs
```

迁移时应先保留原有公开函数名，通过 `mod.rs` 重新导出函数。这样页面层的调用路径无需一次性大改，单元测试也可以逐步迁移。

## 六、扩展新功能时的规则

1. 先在 `core` 写纯算法和边界条件测试。
2. 再在对应的 `modules` 页面增加输入、运行和下载状态。
3. 在 `catalog.rs` 增加唯一工具 ID、中英文名称和说明。
4. 在 `assets/previews` 增加同名 SVG 卡片图。
5. 在 `examples` 增加可重复的示例数据。
6. 更新 `README_zh.md`、`CHANGELOG.md` 和测试中的工具数量。
7. 用 R、SciPy、SeqKit 或 Biopython 对数值结果做交叉验证。

目前的 Rust 源码是正式开发基线。`offline/BioSkiff_v0.62.html` 方便快速试用和演示，离线版中的 JavaScript 算法需要与 Rust 核心同步维护。
