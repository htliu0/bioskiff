#[derive(Clone, Debug, PartialEq)]
pub struct SequenceRecord {
    pub id: String,
    pub sequence: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FastaSummary {
    pub count: usize,
    pub total_bases: usize,
    pub min_length: usize,
    pub max_length: usize,
    pub n50: usize,
    pub gc_percent: f64,
}

pub fn parse_fasta(input: &str) -> Result<Vec<SequenceRecord>, String> {
    let mut records = Vec::new();
    let mut current_id: Option<String> = None;
    let mut current_seq = String::new();

    for raw_line in input.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(header) = line.strip_prefix('>') {
            if let Some(id) = current_id.take() {
                if current_seq.is_empty() {
                    return Err(format!("FASTA record '{}' has an empty sequence.", id));
                }
                records.push(SequenceRecord { id, sequence: std::mem::take(&mut current_seq) });
            }
            if header.trim().is_empty() {
                return Err("FASTA headers must contain an identifier.".into());
            }
            current_id = Some(header.trim().to_string());
        } else {
            if current_id.is_none() {
                return Err("Sequence data was found before the first FASTA header ('>').".into());
            }
            if line.chars().any(|c| !c.is_ascii_graphic() && !c.is_whitespace()) {
                return Err("Non-ASCII symbols found in sequence data.".into());
            }
            current_seq.extend(line.chars().filter(|c| !c.is_whitespace()));
        }
    }

    if let Some(id) = current_id {
        if current_seq.is_empty() {
            return Err(format!("FASTA record '{}' has an empty sequence.", id));
        }
        records.push(SequenceRecord { id, sequence: current_seq });
    }

    if records.is_empty() {
        return Err("No FASTA records were found.".into());
    }
    Ok(records)
}

pub fn reverse(sequence: &str) -> String {
    sequence.chars().rev().collect()
}

fn complement_base(base: char, rna: bool) -> char {
    let mapped = match base.to_ascii_uppercase() {
        'A' if rna => 'U',
        'A' => 'T',
        'T' | 'U' => 'A',
        'C' => 'G',
        'G' => 'C',
        'R' => 'Y',
        'Y' => 'R',
        'K' => 'M',
        'M' => 'K',
        'B' => 'V',
        'V' => 'B',
        'D' => 'H',
        'H' => 'D',
        'S' => 'S',
        'W' => 'W',
        'N' => 'N',
        other => other,
    };
    if base.is_ascii_lowercase() { mapped.to_ascii_lowercase() } else { mapped }
}

pub fn complement(sequence: &str) -> String {
    sequence.chars().map(|base| complement_base(base, false)).collect()
}

pub fn reverse_complement(sequence: &str) -> String {
    complement(sequence).chars().rev().collect()
}

pub fn rna_complement(sequence: &str) -> String {
    sequence.chars().map(|base| complement_base(base, true)).collect()
}

pub fn rna_reverse_complement(sequence: &str) -> String {
    rna_complement(sequence).chars().rev().collect()
}

pub fn dna_to_rna(sequence: &str) -> String {
    sequence.chars().map(|c| match c {
        'T' => 'U',
        't' => 'u',
        _ => c,
    }).collect()
}

pub fn rna_to_dna(sequence: &str) -> String {
    sequence.chars().map(|c| match c {
        'U' => 'T',
        'u' => 't',
        _ => c,
    }).collect()
}

pub fn transform_fasta(input: &str, operation: &str) -> Result<String, String> {
    let records = parse_fasta(input)?;
    let mut output = String::new();

    for record in records {
        let transformed = match operation {
            "reverse" => reverse(&record.sequence),
            "complement" => complement(&record.sequence),
            "reverse_complement" => reverse_complement(&record.sequence),
            "rna_complement" => rna_complement(&record.sequence),
            "rna_reverse_complement" => rna_reverse_complement(&record.sequence),
            "dna_to_rna" => dna_to_rna(&record.sequence),
            "rna_to_dna" => rna_to_dna(&record.sequence),
            "translate" => translate_dna(&record.sequence),
            _ => return Err("Unknown sequence operation.".into()),
        };

        output.push('>');
        output.push_str(&record.id);
        output.push('\n');
        for chunk in transformed.as_bytes().chunks(80) {
            output.push_str(std::str::from_utf8(chunk).unwrap_or(""));
            output.push('\n');
        }
    }
    Ok(output)
}


/// Translate a DNA or RNA sequence in reading frame 1.
/// Incomplete trailing codons are ignored and unknown codons become `X`.
pub fn translate_dna(sequence: &str) -> String {
    let normalized: String = sequence.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c.to_ascii_uppercase() { 'U' => 'T', other => other })
        .collect();
    normalized.as_bytes().chunks(3)
        .filter(|codon| codon.len() == 3)
        .map(|codon| codon_to_amino_acid(codon))
        .collect()
}

fn codon_to_amino_acid(codon: &[u8]) -> char {
    let codon = std::str::from_utf8(codon).unwrap_or("");
    match codon {
        "TTT" | "TTC" => 'F', "TTA" | "TTG" | "CTT" | "CTC" | "CTA" | "CTG" => 'L',
        "ATT" | "ATC" | "ATA" => 'I', "ATG" => 'M',
        "GTT" | "GTC" | "GTA" | "GTG" => 'V', "TCT" | "TCC" | "TCA" | "TCG" | "AGT" | "AGC" => 'S',
        "CCT" | "CCC" | "CCA" | "CCG" => 'P', "ACT" | "ACC" | "ACA" | "ACG" => 'T',
        "GCT" | "GCC" | "GCA" | "GCG" => 'A', "TAT" | "TAC" => 'Y',
        "TAA" | "TAG" | "TGA" => '*', "CAT" | "CAC" => 'H', "CAA" | "CAG" => 'Q',
        "AAT" | "AAC" => 'N', "AAA" | "AAG" => 'K', "GAT" | "GAC" => 'D',
        "GAA" | "GAG" => 'E', "TGT" | "TGC" => 'C', "TGG" => 'W',
        "CGT" | "CGC" | "CGA" | "CGG" | "AGA" | "AGG" => 'R',
        "GGT" | "GGC" | "GGA" | "GGG" => 'G', _ => 'X',
    }
}

pub fn summarize_fasta(input: &str) -> Result<FastaSummary, String> {
    let records = parse_fasta(input)?;
    let mut lengths: Vec<usize> = records.iter().map(|r| r.sequence.len()).collect();
    let total_bases: usize = lengths.iter().sum();
    let gc_count: usize = records.iter()
        .flat_map(|r| r.sequence.chars())
        .filter(|c| matches!(c.to_ascii_uppercase(), 'G' | 'C'))
        .count();

    lengths.sort_unstable();
    let min_length = *lengths.first().unwrap_or(&0);
    let max_length = *lengths.last().unwrap_or(&0);

    let mut descending = lengths.clone();
    descending.sort_unstable_by(|a, b| b.cmp(a));
    let mut cumulative = 0usize;
    let mut n50 = 0usize;
    for len in descending {
        cumulative += len;
        if cumulative * 2 >= total_bases {
            n50 = len;
            break;
        }
    }

    let gc_percent = if total_bases == 0 { 0.0 } else { gc_count as f64 * 100.0 / total_bases as f64 };
    Ok(FastaSummary {
        count: records.len(),
        total_bases,
        min_length,
        max_length,
        n50,
        gc_percent,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct FastqSummary {
    pub reads: usize,
    pub total_bases: usize,
    pub q20_percent: f64,
    pub q30_percent: f64,
    pub mean_length: f64,
}

pub fn summarize_fastq(input: &str) -> Result<FastqSummary, String> {
    let lines: Vec<&str> = input.lines().map(str::trim_end).filter(|l| !l.is_empty()).collect();
    if lines.is_empty() || lines.len() % 4 != 0 {
        return Err("FASTQ must contain complete four-line records.".into());
    }

    let mut reads = 0usize;
    let mut total_bases = 0usize;
    let mut q20 = 0usize;
    let mut q30 = 0usize;

    for record in lines.chunks(4) {
        if !record[0].starts_with('@') || !record[2].starts_with('+') {
            return Err(format!("Invalid FASTQ record near read {}.", reads + 1));
        }
        let seq_len = record[1].len();
        if seq_len != record[3].len() {
            return Err(format!("Sequence and quality lengths differ in read {}.", reads + 1));
        }
        if !record[3].bytes().all(|b| (33..=126).contains(&b)) {
            return Err(format!("Invalid Phred+33 quality in read {}.", reads + 1));
        }
        reads += 1;
        total_bases += seq_len;
        for quality in record[3].bytes() {
            let score = quality.saturating_sub(33);
            if score >= 20 { q20 += 1; }
            if score >= 30 { q30 += 1; }
        }
    }

    let q20_percent = if total_bases == 0 { 0.0 } else { q20 as f64 * 100.0 / total_bases as f64 };
    let q30_percent = if total_bases == 0 { 0.0 } else { q30 as f64 * 100.0 / total_bases as f64 };
    Ok(FastqSummary {
        reads,
        total_bases,
        q20_percent,
        q30_percent,
        mean_length: if reads == 0 { 0.0 } else { total_bases as f64 / reads as f64 },
    })
}


#[derive(Clone, Debug, PartialEq)]
pub struct ProteinSummary {
    pub records: usize,
    pub total_amino_acids: usize,
    pub mean_length: f64,
    pub per_record: Vec<(String, usize, f64)>,
    pub composition: Vec<(char, usize)>,
}

pub fn summarize_protein_fasta(input: &str) -> Result<ProteinSummary, String> {
    use std::collections::BTreeMap;

    let records = parse_fasta(input)?;
    let all_look_like_nucleotide = records.iter().all(|record| {
        record.sequence.chars().all(|c| "ACGTUNRYKMSWBDHV".contains(c.to_ascii_uppercase()))
    });
    if all_look_like_nucleotide {
        return Err("The input looks like a nucleotide sequence. Please load a protein FASTA before running protein statistics.".into());
    }

    let residue_mass = |aa: char| -> Option<f64> {
        match aa {
            'A' => Some(71.0788), 'R' => Some(156.1875), 'N' => Some(114.1038),
            'D' => Some(115.0886), 'C' => Some(103.1388), 'E' => Some(129.1155),
            'Q' => Some(128.1307), 'G' => Some(57.0519), 'H' => Some(137.1411),
            'I' => Some(113.1594), 'L' => Some(113.1594), 'K' => Some(128.1741),
            'M' => Some(131.1926), 'F' => Some(147.1766), 'P' => Some(97.1167),
            'S' => Some(87.0782), 'T' => Some(101.1051), 'W' => Some(186.2132),
            'Y' => Some(163.1760), 'V' => Some(99.1326), 'X' => Some(110.0),
            _ => None,
        }
    };

    let mut total_amino_acids = 0usize;
    let mut composition: BTreeMap<char, usize> = BTreeMap::new();
    let mut per_record = Vec::new();

    for record in &records {
        let mut mass = 18.01528_f64; // add terminal water for a linear peptide
        let mut length = 0usize;
        for raw in record.sequence.chars() {
            let aa = raw.to_ascii_uppercase();
            if let Some(weight) = residue_mass(aa) {
                mass += weight;
                *composition.entry(aa).or_insert(0) += 1;
                length += 1;
            } else {
                return Err(format!("Unsupported amino-acid symbol '{}' in protein record '{}'.", raw, record.id));
            }
        }
        if length == 0 {
            return Err(format!("Protein record '{}' is empty.", record.id));
        }
        total_amino_acids += length;
        per_record.push((record.id.clone(), length, mass));
    }

    Ok(ProteinSummary {
        records: records.len(),
        total_amino_acids,
        mean_length: total_amino_acids as f64 / records.len() as f64,
        per_record,
        composition: composition.into_iter().collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverse_complement_is_correct() {
        assert_eq!(reverse_complement("ATGC"), "GCAT");
    }

    #[test]
    fn fasta_parser_reads_multiple_records() {
        let data = ">a\nATGC\n>b\nGGCC\n";
        assert_eq!(parse_fasta(data).unwrap().len(), 2);
    }

    #[test]
    fn translates_standard_codons_and_ignores_partial_tail() {
        assert_eq!(translate_dna("ATGGCCATTGTA"), "MAIV");
        assert_eq!(translate_dna("ATGTAA"), "M*");
    }
}
