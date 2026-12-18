#[derive(Clone, Debug, PartialEq)]
pub struct DescriptiveStats {
    pub n: usize,
    pub mean: f64,
    pub median: f64,
    pub sd: f64,
    pub se: f64,
    pub min: f64,
    pub max: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TestResult {
    pub statistic: f64,
    pub df: f64,
    pub p_value: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CorrelationResult {
    pub r: f64,
    pub p_value: f64,
    pub n: usize,
}

pub fn parse_numbers(input: &str) -> Result<Vec<f64>, String> {
    let mut values = Vec::new();
    for token in input.split(|c: char| matches!(c, ',' | ';' | '，' | '；') || c.is_whitespace()) {
        let token = token.trim();
        if token.is_empty() { continue; }
        let value = token.parse::<f64>()
            .map_err(|_| format!("'{}' is not a valid number.", token))?;
        if !value.is_finite() {
            return Err("Input contains a non-finite number.".into());
        }
        values.push(value);
    }
    if values.is_empty() {
        return Err("Please enter at least one numeric value.".into());
    }
    Ok(values)
}

pub fn descriptive(values: &[f64]) -> Result<DescriptiveStats, String> {
    if values.is_empty() { return Err("No numeric values were supplied.".into()); }
    let n = values.len();
    let mean = values.iter().sum::<f64>() / n as f64;
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let median = if n % 2 == 0 {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    } else {
        sorted[n / 2]
    };
    let variance = if n > 1 {
        values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1) as f64
    } else { 0.0 };
    let sd = variance.sqrt();
    Ok(DescriptiveStats {
        n,
        mean,
        median,
        sd,
        se: if n > 0 { sd / (n as f64).sqrt() } else { 0.0 },
        min: sorted[0],
        max: sorted[n - 1],
    })
}


#[derive(Clone, Debug, PartialEq)]
pub struct ConfidenceInterval {
    pub mean: f64,
    pub lower: f64,
    pub upper: f64,
    pub confidence: f64,
}

/// A two-sided 95% confidence interval for a sample mean.
/// Critical values are tabulated through 30 degrees of freedom and use the
/// normal limit for larger samples.
pub fn mean_confidence_interval(values: &[f64]) -> Result<ConfidenceInterval, String> {
    if values.len() < 2 {
        return Err("A confidence interval requires at least two observations.".into());
    }
    let summary = descriptive(values)?;
    let critical = t_critical_95(values.len() - 1);
    let margin = critical * summary.se;
    Ok(ConfidenceInterval {
        mean: summary.mean,
        lower: summary.mean - margin,
        upper: summary.mean + margin,
        confidence: 0.95,
    })
}

fn t_critical_95(df: usize) -> f64 {
    const VALUES: [f64; 30] = [
        12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228,
        2.201, 2.179, 2.160, 2.145, 2.131, 2.120, 2.110, 2.101, 2.093, 2.086,
        2.080, 2.074, 2.069, 2.064, 2.060, 2.056, 2.052, 2.048, 2.045, 2.042,
    ];
    VALUES.get(df.saturating_sub(1)).copied().unwrap_or(1.960)
}

pub fn welch_t_test(a: &[f64], b: &[f64]) -> Result<TestResult, String> {
    if a.len() < 2 || b.len() < 2 {
        return Err("Welch's t-test requires at least two observations in each group.".into());
    }
    let sa = descriptive(a)?;
    let sb = descriptive(b)?;
    let va = sa.sd.powi(2);
    let vb = sb.sd.powi(2);
    let na = a.len() as f64;
    let nb = b.len() as f64;
    let se2 = va / na + vb / nb;
    if se2 <= 0.0 {
        return Err("The standard error is zero; the test statistic is undefined.".into());
    }
    let t = (sa.mean - sb.mean) / se2.sqrt();
    let denominator = (va / na).powi(2) / (na - 1.0) + (vb / nb).powi(2) / (nb - 1.0);
    if denominator <= 0.0 {
        return Err("Welch degrees of freedom could not be calculated.".into());
    }
    let df = se2.powi(2) / denominator;
    let x = df / (df + t * t);
    let p = regularized_beta(x, df / 2.0, 0.5);
    Ok(TestResult { statistic: t, df, p_value: p.clamp(0.0, 1.0) })
}

pub fn pearson_correlation(x: &[f64], y: &[f64]) -> Result<CorrelationResult, String> {
    if x.len() != y.len() || x.len() < 3 {
        return Err("Pearson correlation requires paired vectors with at least three observations.".into());
    }
    let n = x.len();
    let mx = x.iter().sum::<f64>() / n as f64;
    let my = y.iter().sum::<f64>() / n as f64;
    let sxx = x.iter().map(|v| (v - mx).powi(2)).sum::<f64>();
    let syy = y.iter().map(|v| (v - my).powi(2)).sum::<f64>();
    if sxx == 0.0 || syy == 0.0 {
        return Err("Correlation is undefined when either variable has zero variance.".into());
    }
    let sxy = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum::<f64>();
    let r = (sxy / (sxx * syy).sqrt()).clamp(-1.0, 1.0);
    let p = if r.abs() >= 1.0 {
        0.0
    } else {
        let df = (n - 2) as f64;
        let t2 = r * r * df / (1.0 - r * r);
        regularized_beta(df / (df + t2), df / 2.0, 0.5)
    };
    Ok(CorrelationResult { r, p_value: p.clamp(0.0, 1.0), n })
}

pub fn one_way_anova(groups: &[Vec<f64>]) -> Result<TestResult, String> {
    if groups.len() < 2 || groups.iter().any(|g| g.len() < 2) {
        return Err("One-way ANOVA requires at least two groups and at least two values per group.".into());
    }
    let total_n: usize = groups.iter().map(Vec::len).sum();
    let grand_mean = groups.iter().flatten().sum::<f64>() / total_n as f64;
    let ss_between = groups.iter().map(|g| {
        let mean = g.iter().sum::<f64>() / g.len() as f64;
        g.len() as f64 * (mean - grand_mean).powi(2)
    }).sum::<f64>();
    let ss_within = groups.iter().map(|g| {
        let mean = g.iter().sum::<f64>() / g.len() as f64;
        g.iter().map(|v| (v - mean).powi(2)).sum::<f64>()
    }).sum::<f64>();

    let df1 = (groups.len() - 1) as f64;
    let df2 = (total_n - groups.len()) as f64;
    if df2 <= 0.0 || ss_within == 0.0 {
        return Err("ANOVA cannot be calculated: residual variance is zero or degrees of freedom are invalid.".into());
    }
    let f = (ss_between / df1) / (ss_within / df2);
    let x = df2 / (df2 + df1 * f);
    let p = regularized_beta(x, df2 / 2.0, df1 / 2.0);
    Ok(TestResult { statistic: f, df: df1, p_value: p.clamp(0.0, 1.0) })
}

// Regularized incomplete beta function, used for Student-t and F distribution
// tail probabilities. This is a numerical implementation, not a normal approximation.
fn regularized_beta(x: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 { return 0.0; }
    if x >= 1.0 { return 1.0; }
    let log_bt = ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b)
        + a * x.ln() + b * (1.0 - x).ln();
    let bt = log_bt.exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        bt * beta_continued_fraction(a, b, x) / a
    } else {
        1.0 - bt * beta_continued_fraction(b, a, 1.0 - x) / b
    }
}

fn beta_continued_fraction(a: f64, b: f64, x: f64) -> f64 {
    const MAX_ITER: usize = 200;
    const EPS: f64 = 3.0e-14;
    const FPMIN: f64 = 1.0e-300;

    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FPMIN { d = FPMIN; }
    d = 1.0 / d;
    let mut h = d;

    for m in 1..=MAX_ITER {
        let m_f = m as f64;
        let m2 = 2.0 * m_f;
        let mut aa = m_f * (b - m_f) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN { d = FPMIN; }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN { c = FPMIN; }
        d = 1.0 / d;
        h *= d * c;

        aa = -(a + m_f) * (qab + m_f) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN { d = FPMIN; }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN { c = FPMIN; }
        d = 1.0 / d;
        let delta = d * c;
        h *= delta;
        if (delta - 1.0).abs() < EPS { break; }
    }
    h
}

fn ln_gamma(z: f64) -> f64 {
    const COEFFS: [f64; 8] = [
        676.5203681218851,
        -1259.1392167224028,
        771.3234287776531,
        -176.6150291621406,
        12.507343278686905,
        -0.13857109526572012,
        9.984369578019572e-6,
        1.5056327351493116e-7,
    ];
    if z < 0.5 {
        return std::f64::consts::PI.ln()
            - (std::f64::consts::PI * z).sin().ln()
            - ln_gamma(1.0 - z);
    }
    let z = z - 1.0;
    let mut x = 0.99999999999980993;
    for (i, coefficient) in COEFFS.iter().enumerate() {
        x += coefficient / (z + i as f64 + 1.0);
    }
    let t = z + COEFFS.len() as f64 - 0.5;
    0.5 * (2.0 * std::f64::consts::PI).ln() + (z + 0.5) * t.ln() - t + x.ln()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn welch_test_returns_valid_p_value() {
        let result = welch_t_test(&[1.0, 2.0, 3.0], &[5.0, 6.0, 7.0]).unwrap();
        assert!(result.p_value >= 0.0 && result.p_value <= 1.0);
        assert!(result.statistic < 0.0);
    }

    #[test]
    fn perfect_correlation_is_one() {
        let result = pearson_correlation(&[1.0, 2.0, 3.0], &[2.0, 4.0, 6.0]).unwrap();
        assert!((result.r - 1.0).abs() < 1e-12);
    }

    #[test]
    fn confidence_interval_contains_the_sample_mean() {
        let result = mean_confidence_interval(&[1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
        assert!(result.lower < result.mean && result.mean < result.upper);
        assert!((result.mean - 3.0).abs() < 1e-12);
    }
}
