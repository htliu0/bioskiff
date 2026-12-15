# Changelog

## BioSkiff v0.6

- Adopted the BioSkiff name and the original four-section homepage graphic.
- Added clickable quadrants, clickable ring labels, four galleries and 28 individual tool URLs.
- Added bilingual search, quick access, breadcrumbs and narrow-screen navigation.
- Added matching FASTQ, protein, RNA, cleanup and proportion examples.
- Added text report downloads, numeric scatter coordinates, labeled plot axes and small p-value formatting.
- Added navigation and module tests, a Windows check script and a standalone offline HTML edition.

## 0.5.0

- Rebuilt the project as a modular Yew + Rust + WebAssembly application.
- Split core algorithms, reusable components, app shell and four product modules.
- Added FASTA reverse, DNA/RNA complement and reverse-complement, and DNA/RNA conversion.
- Added FASTA summary, FASTQ Q20/Q30 summary and protein sequence composition / approximate molecular weight.
- Added CSV/TSV preview, missing-row removal, duplicate-row removal and transpose.
- Added Log2(x+1), Log10(x+1), ln(x+1), square-root, arcsine square-root, Z-score and Min-Max transformations.
- Added descriptive statistics, Welch independent t-test, Pearson correlation and one-way ANOVA.
- Added SVG bar, line and scatter charts.
- Added bilingual UI, local file import, local download and GitHub Pages workflow.

## 0.5.0 build fixes

- Fixed Yew `AttrValue` inference by passing translated static strings directly to `FileUpload.label`.
- Removed unused `JsCast` imports reported by the compiler.
- Removed unused visualization notice state; invalid numeric input is already reported by the dedicated validation branch.
