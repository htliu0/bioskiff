fn escape(text: &str) -> String {
    text.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&apos;")
}

fn tick(v: f64) -> String {
    if v.abs() >= 1e5 || (v != 0.0 && v.abs() < 0.001) { format!("{:.2e}",v) }
    else { format!("{:.3}",v).trim_end_matches('0').trim_end_matches('.').to_string() }
}

/// Scatter plots use a numeric x-axis when numeric coordinates are supplied.
/// Otherwise points have the same category spacing as in v0.5.
pub fn build_svg(labels: &[String], values: &[f64], kind: &str, title: &str) -> String {
    if values.is_empty() { return String::new(); }
    let n = values.len();
    let min = values.iter().copied().fold(0.0_f64,f64::min);
    let mut max = values.iter().copied().fold(0.0_f64,f64::max);
    if min == max { max = min + 1.0; }
    let y = |v: f64| 302.0 - 236.0 * (v-min)/(max-min);
    let slot = 624.0 / n as f64;
    let numeric: Option<Vec<f64>> = if kind == "scatter" && labels.len()==n {
        labels.iter().map(|l| l.parse::<f64>().ok().filter(|v| v.is_finite())).collect()
    } else { None };
    let xs = numeric.as_deref().unwrap_or(&[]);
    let lo = xs.iter().copied().fold(f64::INFINITY,f64::min);
    let hi = xs.iter().copied().fold(f64::NEG_INFINITY,f64::max);
    let x = |i: usize| match numeric.as_ref() {
        None => 80.0 + (i as f64 + 0.5)*slot,
        Some(a) if hi>lo => 92.0 + 600.0*(a[i]-lo)/(hi-lo),
        Some(_) => 392.0,
    };
    let mut svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 760 364" font-family="Arial,sans-serif" fill="#142d4a" font-size="13"><rect width="760" height="364" fill="#fff"/><text x="392" y="32" font-weight="bold" font-size="19" text-anchor="middle">{}</text>"##, escape(title));
    for i in 0..=4 {
        let v = min + (max-min) * i as f64 / 4.0;
        svg.push_str(&format!(r##"<path d="M80 {0}h624" stroke="#e1e9f3"/><text x="70" y="{0}" dy="4" text-anchor="end">{1}</text>"##,y(v),tick(v)));
    }
    svg.push_str(&format!(r##"<path d="M80 66V302M80 {}h624" stroke="#60738a" fill="none"/>"##,y(0.0)));
    if kind=="line" {
        let points = values.iter().enumerate().map(|(i,v)| format!("{:.3},{:.3}",x(i),y(*v))).collect::<Vec<_>>().join(" ");
        svg.push_str(&format!(r##"<polyline points="{}" stroke="#1678ce" stroke-width="3" fill="none"/>"##,points));
    }
    for (i,&v) in values.iter().enumerate() {
        let cx = x(i);
        if kind=="bar" {
            svg.push_str(&format!(r##"<rect x="{}" width="{}" y="{}" height="{}" fill="#1689d4" rx="2"/>"##, cx-slot*0.29,slot*0.58,y(v).min(y(0.0)),(y(v)-y(0.0)).abs()));
        } else {
            svg.push_str(&format!(r##"<circle cx="{}" cy="{}" r="5" fill="#0875c5"/>"##,cx,y(v)));
        }
        if numeric.is_none() && i % ((n+9)/10) == 0 {
            let label = labels.get(i).map(|s| escape(s)).unwrap_or_else(|| (i+1).to_string());
            svg.push_str(&format!(r#"<text x="{}" y="330" text-anchor="middle">{}</text>"#,cx,label));
        }
    }
    if numeric.is_some() {
        if hi>lo {
            for i in 0..=4 {
                svg.push_str(&format!(r#"<text x="{}" y="330" text-anchor="middle">{}</text>"#,92+i*150,tick(lo+(hi-lo)*i as f64/4.0)));
            }
        } else {
            svg.push_str(&format!(r#"<text x="392" y="330" text-anchor="middle">{}</text>"#,tick(lo)));
        }
    }
    svg.push_str("</svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numeric_x_and_safe_labels() {
        let labels = ["0","1","10"].map(String::from);
        let svg = build_svg(&labels,&[0.,2.,1.],"scatter","a <b>");
        assert!(svg.contains("cx=\"152\"") && svg.contains("a &lt;b&gt;"));
    }
}
