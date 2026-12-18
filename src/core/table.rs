use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformKind {
    Log2,
    Log10,
    Ln,
    SquareRoot,
    ArcsineSqrt,
    ZScore,
    MinMax,
}

impl TransformKind {
    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "log2" => Some(Self::Log2),
            "log10" => Some(Self::Log10),
            "ln" => Some(Self::Ln),
            "sqrt" => Some(Self::SquareRoot),
            "arcsine" => Some(Self::ArcsineSqrt),
            "zscore" => Some(Self::ZScore),
            "minmax" => Some(Self::MinMax),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Log2 => "log2_x_plus_1",
            Self::Log10 => "log10_x_plus_1",
            Self::Ln => "ln_x_plus_1",
            Self::SquareRoot => "sqrt",
            Self::ArcsineSqrt => "arcsine_sqrt",
            Self::ZScore => "zscore",
            Self::MinMax => "minmax",
        }
    }
}

pub fn parse_auto(input: &str) -> Result<Table, String> {
    let first_line = input.lines().find(|line| !line.trim().is_empty()).unwrap_or("");
    let tabs = first_line.matches('\t').count();
    let commas = first_line.matches(',').count();
    let delimiter = if tabs > commas { '\t' } else { ',' };
    parse_delimited(input, delimiter)
}

pub fn parse_delimited(input: &str, delimiter: char) -> Result<Table, String> {
    let mut records: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if in_quotes && chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            }
            c if c == delimiter && !in_quotes => {
                row.push(std::mem::take(&mut field));
            }
            '\n' if !in_quotes => {
                row.push(std::mem::take(&mut field));
                if !(row.len() == 1 && row[0].is_empty()) {
                    records.push(std::mem::take(&mut row));
                } else {
                    row.clear();
                }
            }
            '\r' if !in_quotes => {}
            _ => field.push(ch),
        }
    }

    if in_quotes {
        return Err("The table contains an unclosed quoted field.".into());
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        records.push(row);
    }
    if records.is_empty() {
        return Err("No table data was found.".into());
    }

    let headers = records.remove(0);
    if headers.is_empty() {
        return Err("The table header is empty.".into());
    }

    let width = headers.len();
    let mut rows = Vec::with_capacity(records.len());
    for (index, mut record) in records.into_iter().enumerate() {
        if record.len() > width {
            return Err(format!("Row {} has more fields than the header.", index + 2));
        }
        while record.len() < width {
            record.push(String::new());
        }
        rows.push(record);
    }

    Ok(Table { headers, rows })
}

fn escape_field(value: &str, delimiter: char) -> String {
    if value.contains(delimiter) || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

impl Table {
    pub fn to_delimited(&self, delimiter: char) -> String {
        let mut output = String::new();
        output.push_str(&self.headers.iter().map(|v| escape_field(v, delimiter)).collect::<Vec<_>>().join(&delimiter.to_string()));
        output.push('\n');
        for row in &self.rows {
            output.push_str(&row.iter().map(|v| escape_field(v, delimiter)).collect::<Vec<_>>().join(&delimiter.to_string()));
            output.push('\n');
        }
        output
    }

    pub fn drop_missing_rows(&self) -> Self {
        let rows = self.rows.iter()
            .filter(|row| row.iter().all(|value| !value.trim().is_empty()))
            .cloned()
            .collect();
        Self { headers: self.headers.clone(), rows }
    }


    /// Fill blank cells in one numeric column with that column's observed mean.
    pub fn fill_missing_numeric_mean(&self, column: usize) -> Result<Self, String> {
        if column >= self.headers.len() {
            return Err("Please select a valid numeric column.".into());
        }
        let mut values = Vec::new();
        for (index, row) in self.rows.iter().enumerate() {
            let value = row.get(column).map(|s| s.trim()).unwrap_or("");
            if !value.is_empty() {
                let parsed = value.parse::<f64>()
                    .map_err(|_| format!("Row {} contains a non-numeric value.", index + 2))?;
                if !parsed.is_finite() {
                    return Err(format!("Row {} contains a non-finite value.", index + 2));
                }
                values.push(parsed);
            }
        }
        if values.is_empty() {
            return Err("The selected column has no observed numeric values.".into());
        }
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let mut output = self.clone();
        for row in &mut output.rows {
            if row[column].trim().is_empty() {
                row[column] = format!("{:.8}", mean);
            }
        }
        Ok(output)
    }

    pub fn remove_duplicate_rows(&self) -> Self {
        let mut seen = HashSet::new();
        let rows = self.rows.iter()
            .filter(|row| seen.insert(row.join("\u{1f}")))
            .cloned()
            .collect();
        Self { headers: self.headers.clone(), rows }
    }

    pub fn transpose(&self) -> Self {
        let mut matrix = Vec::with_capacity(self.rows.len() + 1);
        matrix.push(self.headers.clone());
        matrix.extend(self.rows.clone());

        let width = matrix.iter().map(Vec::len).max().unwrap_or(0);
        let mut transposed: Vec<Vec<String>> = Vec::with_capacity(width);
        for col in 0..width {
            transposed.push(matrix.iter()
                .map(|row| row.get(col).cloned().unwrap_or_default())
                .collect());
        }

        if transposed.is_empty() {
            return self.clone();
        }
        let headers = transposed.remove(0);
        let rows = transposed;
        Self { headers, rows }
    }
}

pub fn transform_column(table: &Table, column: usize, kind: TransformKind) -> Result<Table, String> {
    if column >= table.headers.len() {
        return Err("Please select a valid numeric column.".into());
    }

    let mut values: Vec<Option<f64>> = Vec::with_capacity(table.rows.len());
    for (index, row) in table.rows.iter().enumerate() {
        let raw = row.get(column).map(|s| s.trim()).unwrap_or("");
        if raw.is_empty() {
            values.push(None);
        } else {
            let value = raw.parse::<f64>()
                .map_err(|_| format!("Row {} contains a non-numeric value in the selected column.", index + 2))?;
            if !value.is_finite() {
                return Err(format!("Row {} contains a non-finite value.", index + 2));
            }
            values.push(Some(value));
        }
    }

    let present: Vec<f64> = values.iter().filter_map(|v| *v).collect();
    if present.is_empty() {
        return Err("The selected column has no numeric values.".into());
    }

    let mean = present.iter().sum::<f64>() / present.len() as f64;
    let variance = if present.len() > 1 {
        present.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (present.len() - 1) as f64
    } else { 0.0 };
    let sd = variance.sqrt();
    let min = present.iter().copied().fold(f64::INFINITY, f64::min);
    let max = present.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    let mut output = table.clone();
    output.headers.push(format!("{}_{}", table.headers[column], kind.label()));

    for (row_index, row) in output.rows.iter_mut().enumerate() {
        let transformed = match values[row_index] {
            None => String::new(),
            Some(x) => {
                let y = match kind {
                    TransformKind::Log2 => {
                        if x + 1.0 <= 0.0 { return Err("Log2(x+1) requires every value to be greater than -1.".into()); }
                        (x + 1.0).log2()
                    }
                    TransformKind::Log10 => {
                        if x + 1.0 <= 0.0 { return Err("Log10(x+1) requires every value to be greater than -1.".into()); }
                        (x + 1.0).log10()
                    }
                    TransformKind::Ln => {
                        if x + 1.0 <= 0.0 { return Err("Ln(x+1) requires every value to be greater than -1.".into()); }
                        (x + 1.0).ln()
                    }
                    TransformKind::SquareRoot => {
                        if x < 0.0 { return Err("Square-root transformation requires non-negative values.".into()); }
                        x.sqrt()
                    }
                    TransformKind::ArcsineSqrt => {
                        if !(0.0..=1.0).contains(&x) {
                            return Err("Arcsine square-root transformation requires proportions between 0 and 1.".into());
                        }
                        x.sqrt().asin()
                    }
                    TransformKind::ZScore => {
                        if sd == 0.0 { return Err("Z-score cannot be calculated when the column has zero variance.".into()); }
                        (x - mean) / sd
                    }
                    TransformKind::MinMax => {
                        if max == min { 0.0 } else { (x - min) / (max - min) }
                    }
                };
                format!("{:.8}", y)
            }
        };
        row.push(transformed);
    }

    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_quoted_csv() {
        let table = parse_auto("gene,note\nA1,\"hello, world\"\n").unwrap();
        assert_eq!(table.rows[0][1], "hello, world");
    }

    #[test]
    fn log2_transform_adds_a_column() {
        let table = parse_auto("id,value\na,3\nb,7\n").unwrap();
        let out = transform_column(&table, 1, TransformKind::Log2).unwrap();
        assert_eq!(out.headers.len(), 3);
        assert_eq!(out.rows.len(), 2);
    }

    #[test]
    fn fills_missing_numeric_cells_with_the_observed_mean() {
        let table = parse_auto("id,value\na,2\nb,\nc,4\n").unwrap();
        let out = table.fill_missing_numeric_mean(1).unwrap();
        assert_eq!(out.rows[1][1], "3.00000000");
    }
}
