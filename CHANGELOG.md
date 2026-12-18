# Changelog

## BioSkiff v0.62

- SVG layout fix: aligned the four panel cutouts, circular labels, and clickable regions using a shared center, removed artwork overlap, and kept the original 4:3 aspect ratio.

- Renamed the release display name to BioSkiff v0.62 and set the Cargo package version to 0.6.2.
- Replaced the large homepage PNG overview with the lightweight vector asset `assets/overview.svg`.
- Kept the homepage as a module selector and the module pages as card galleries with separate tool workspaces.
- Added DNA/RNA translation in reading frame 1 with standard codons and unknown-codon handling.
- Added mean imputation for blank cells in a selected numeric table column.
- Added a two-sided 95% confidence interval for a sample mean.
- Added an automatic binned histogram with editable SVG export.
- Expanded the catalog from 28 to 32 tools and added four preview cards, examples and hash routes.
- Updated the offline edition, Windows checks, architecture notes and bilingual documentation.

## BioSkiff v0.6

- Adopted the BioSkiff name and the original four-section homepage graphic.
- Added clickable quadrants, clickable ring labels, four galleries and individual tool URLs.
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
