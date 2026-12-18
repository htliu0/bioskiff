//! One catalog drives the image map, cards, search and deep links.
use crate::i18n::tr;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Tool {
    pub id: &'static str,
    title: [&'static str; 2],
    summary: [&'static str; 2],
}

#[derive(PartialEq, Eq)]
pub struct Module {
    pub id: &'static str,
    title: [&'static str; 2],
    summary: [&'static str; 2],
    pub path: &'static str,
    pub tools: &'static [Tool],
}

impl Tool {
    pub fn title(&self, en: bool) -> &'static str { self.title[en as usize] }
    pub fn summary(&self, en: bool) -> &'static str { self.summary[en as usize] }
    pub fn matches(&self, query: &str) -> bool {
        let text = format!("{} {} {} {} {}", self.id, self.title[0], self.title[1], self.summary[0], self.summary[1]).to_lowercase().replace('_', " ");
        query.split_whitespace().all(|part| text.contains(&part.to_lowercase()))
    }
}

impl Module {
    pub fn title(&self, en: bool) -> &'static str { self.title[en as usize] }
    pub fn summary(&self, en: bool) -> &'static str { self.summary[en as usize] }
    pub fn short(&self, en: bool) -> &'static str {
        match self.id {
            "sequence" => tr(en, "序列处理", "Sequences"),
            "preparation" => tr(en, "数据预处理", "Preparation"),
            "analysis" => tr(en, "数据分析", "Analysis"),
            _ => tr(en, "科研可视化", "Visualization"),
        }
    }
    pub fn link(&self) -> String { format!("#/{}", self.id) }
    pub fn tool_link(&self, tool: Tool) -> String { format!("{}/{}", self.link(), tool.id) }
    pub fn get(&self, id: &str) -> Option<Tool> { self.tools.iter().find(|t| t.id == id).copied() }
}

// Coordinates match the 1448 × 1086 artwork. The center disc is excluded.
pub static MODULES: &[Module] = &[
    Module {
        id: "sequence", title: ["序列处理","Sequence Processing"],
        summary: ["DNA、RNA 与蛋白质序列的统计和转换。","Inspect and transform DNA, RNA and protein sequences."],
        path: "M106 44 H651 Q710 44 710 103 V200.3 A330 330 0 0 0 394.39 514 H106 Q47 514 47 455 V103 Q47 44 106 44Z M412.41 514 A312 312 0 0 1 710 218.31 L710 302.43 A228 228 0 0 0 496.56 514Z",
        tools: &[
            Tool { id: "fasta", title: ["FASTA 统计","FASTA summary"],
                   summary: ["统计序列数、总长度、N50 和 GC 含量。","Calculate sequence lengths, N50 and GC content."] },
            Tool { id: "fastq", title: ["FASTQ 质量统计","FASTQ quality"],
                   summary: ["按 Phred+33 统计读长及 Q20、Q30 占比。","Inspect read lengths, Q20 and Q30 using Phred+33."] },
            Tool { id: "protein", title: ["蛋白质统计","Protein summary"],
                   summary: ["统计氨基酸组成并估算每条序列的分子量。","Count residues and estimate molecular weights."] },
            Tool { id: "reverse", title: ["序列反向","Reverse sequence"],
                   summary: ["颠倒每条序列的字符顺序，保留序列 ID。","Reverse each sequence while keeping its ID."] },
            Tool { id: "complement", title: ["DNA 互补","DNA complement"],
                   summary: ["生成互补序列，保留原有碱基顺序。","Complement DNA bases in their original order."] },
            Tool { id: "reverse_complement", title: ["DNA 反向互补","DNA reverse complement"],
                   summary: ["按 5′ 到 3′ 方向输出 DNA 互补链。","Return the complementary strand in 5′ to 3′ order."] },
            Tool { id: "rna_complement", title: ["RNA 互补","RNA complement"],
                   summary: ["将 A 与 U、C 与 G 分别配对。","Pair A with U and C with G in RNA."] },
            Tool { id: "rna_reverse_complement", title: ["RNA 反向互补","RNA reverse complement"],
                   summary: ["按 5′ 到 3′ 方向输出 RNA 互补链。","Return the RNA reverse complement in 5′ to 3′ order."] },
            Tool { id: "dna_to_rna", title: ["DNA 转 RNA","DNA to RNA"],
                   summary: ["将胸腺嘧啶 T 替换为尿嘧啶 U。","Replace thymine (T) with uracil (U)."] },
            Tool { id: "rna_to_dna", title: ["RNA 转 DNA","RNA to DNA"],
                   summary: ["将尿嘧啶 U 替换为胸腺嘧啶 T。","Replace uracil (U) with thymine (T)."] },
            Tool { id: "translate", title: ["DNA 翻译","DNA translation"],
                   summary: ["按阅读框 1 将 DNA 或 RNA 翻译为蛋白质序列。","Translate DNA or RNA into a protein sequence in frame 1."] },
        ],
    },
    Module {
        id: "preparation", title: ["数据整理与预处理","Data Preparation"],
        summary: ["预览、清洗和转换 CSV、TSV 或 TXT 表格。","Inspect, clean and transform CSV, TSV or TXT tables."],
        path: "M797 44 H1342 Q1401 44 1401 103 V455 Q1401 514 1342 514 H1053.61 A330 330 0 0 0 738 200.3 V103 Q738 44 797 44Z M738 218.31 A312 312 0 0 1 1035.59 514 L951.44 514 A228 228 0 0 0 738 302.43Z",
        tools: &[
            Tool { id: "preview", title: ["表格预览","Table preview"],
                   summary: ["查看表头、行列数和前 8 行数据。","Inspect headers, dimensions and the first eight rows."] },
            Tool { id: "drop_missing", title: ["删除缺失行","Drop missing rows"],
                   summary: ["剔除含空白单元格的记录。","Remove rows containing blank cells."] },
            Tool { id: "deduplicate", title: ["删除重复行","Remove duplicates"],
                   summary: ["按整行去重，保留首次出现的记录。","Keep the first occurrence of each unique row."] },
            Tool { id: "transpose", title: ["表格转置","Transpose table"],
                   summary: ["交换行和列，原表首列作为新表头。","Swap rows and columns, including headers."] },
            Tool { id: "log2", title: ["Log₂ 转换","Log₂ transform"],
                   summary: ["对数值列计算 log₂(x + 1)，要求 x > −1。","Calculate log₂(x + 1) for values above −1."] },
            Tool { id: "log10", title: ["Log₁₀ 转换","Log₁₀ transform"],
                   summary: ["对数值列计算 log₁₀(x + 1)，要求 x > −1。","Calculate log₁₀(x + 1) for values above −1."] },
            Tool { id: "ln", title: ["自然对数转换","Natural logarithm"],
                   summary: ["对数值列计算 ln(x + 1)，要求 x > −1。","Calculate ln(x + 1) for values above −1."] },
            Tool { id: "sqrt", title: ["平方根转换","Square root"],
                   summary: ["计算非负数值的平方根。","Take the square root of nonnegative values."] },
            Tool { id: "arcsine", title: ["反正弦平方根转换","Arcsine square root"],
                   summary: ["对 0 至 1 的比例值计算 arcsin(√x)。","Apply arcsin(√x) to proportions from 0 to 1."] },
            Tool { id: "zscore", title: ["Z-score 标准化","Z-score"],
                   summary: ["按样本均值和样本标准差进行标准化。","Center by the mean and divide by the sample SD."] },
            Tool { id: "minmax", title: ["Min-Max 归一化","Min-Max scaling"],
                   summary: ["将一列数值线性缩放到 0 至 1。","Rescale a numeric column to the interval [0, 1]."] },
            Tool { id: "fill_missing", title: ["均值填补缺失值","Mean imputation"],
                   summary: ["用所选数值列的观测均值填补空白单元格。","Fill blank cells with the observed mean of a numeric column."] },
        ],
    },
    Module {
        id: "analysis", title: ["数据分析","Data Analysis"],
        summary: ["描述样本分布，比较组间差异或分析变量相关性。","Summarize samples, compare groups and test correlations."],
        path: "M106 546 H394.39 A330 330 0 0 0 710 859.7 V977 Q710 1036 651 1036 H106 Q47 1036 47 977 V605 Q47 546 106 546Z M710 841.69 A312 312 0 0 1 412.41 546 L496.56 546 A228 228 0 0 0 710 757.57Z",
        tools: &[
            Tool { id: "descriptive", title: ["描述性统计","Descriptive statistics"],
                   summary: ["计算均值、中位数、标准差、标准误和极值。","Calculate mean, median, SD, SE and range."] },
            Tool { id: "welch", title: ["Welch t 检验","Welch’s t-test"],
                   summary: ["比较两组独立样本的均值，允许方差不等。","Compare independent means with unequal variances."] },
            Tool { id: "pearson", title: ["Pearson 相关分析","Pearson correlation"],
                   summary: ["计算配对数据的相关系数和双侧 p 值。","Measure linear correlation and its two-sided p-value."] },
            Tool { id: "anova", title: ["单因素方差分析","One-way ANOVA"],
                   summary: ["比较多个组的均值，输出 F 统计量和 p 值。","Compare group means using the F statistic and p-value."] },
            Tool { id: "ci", title: ["均值 95% 置信区间","95% mean confidence interval"],
                   summary: ["根据样本标准误和 t 临界值估计均值区间。","Estimate a mean interval using the sample SE and t critical value."] },
        ],
    },
    Module {
        id: "visualization", title: ["科研可视化","Scientific Visualization"],
        summary: ["调整图形和数据，实时预览并导出可编辑的 SVG。","Edit your data, preview the plot and export an editable SVG."],
        path: "M1053.61 546 H1342 Q1401 546 1401 605 V977 Q1401 1036 1342 1036 H797 Q738 1036 738 977 V859.7 A330 330 0 0 0 1053.61 546Z M1035.59 546 A312 312 0 0 1 738 841.69 L738 757.57 A228 228 0 0 0 951.44 546Z",
        tools: &[
            Tool { id: "bar", title: ["柱状图","Bar plot"],
                   summary: ["用柱高比较不同类别的数值。","Compare values across categories using bars."] },
            Tool { id: "line", title: ["折线图","Line plot"],
                   summary: ["按数据顺序连接各点，观察变化趋势。","Show a trend across ordered observations."] },
            Tool { id: "scatter", title: ["散点图","Scatter plot"],
                   summary: ["按横纵坐标展示每组观测值。","Plot observations with numeric X and Y coordinates."] },
            Tool { id: "histogram", title: ["直方图","Histogram"],
                   summary: ["按数据范围自动分箱，观察数值分布。","Bin numeric values automatically to inspect their distribution."] },
        ],
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Home,
    Gallery(&'static Module),
    Tool(&'static Module, Tool),
}

impl Route {
    pub fn parse(hash: &str) -> Self {
        let path = hash.trim_start_matches('#').trim_matches('/');
        let (id, tail) = path.split_once('/').unwrap_or((path, ""));
        let Some(module) = MODULES.iter().find(|m| m.id == id) else { return Self::Home };
        match module.get(tail) {
            Some(tool) => Self::Tool(module, tool),
            None => Self::Gallery(module),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_links_resolve() {
        let mut ids = std::collections::HashSet::new();
        for m in MODULES {
            assert!(Route::parse(&m.link()) == Route::Gallery(m));
            for &t in m.tools {
                assert!(ids.insert(t.id));
                assert!(Route::parse(&m.tool_link(t)) == Route::Tool(m, t));
            }
        }
        assert_eq!(ids.len(), 32);
        assert!(Route::parse("#/bad") == Route::Home);
        assert!(Route::parse("#/analysis/bar") == Route::Gallery(&MODULES[2]));
    }
}
