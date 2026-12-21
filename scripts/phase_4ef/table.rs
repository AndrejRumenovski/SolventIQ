//! Simple unquoted numeric reporting sheet. Direction-positive improvement.
fn main() {
    let rows = std::fs::read_to_string("research/phase_4e/comparison.csv").unwrap();
    for (i, line) in rows.lines().enumerate() {
        let fields: Vec<_> = line.split(',').collect();
        assert_eq!(fields.len(), 12);
        let suffix = if i == 0 {
            "absolute_improvement,relative_improvement_pct".to_owned()
        } else if let (Ok(a), Ok(b)) = (fields[2].parse::<f64>(), fields[3].parse::<f64>()) {
            let v = if fields[1] == "min" { a - b } else { b - a };
            if a > 0. {
                format!("{v:.7},{:.3}", 100. * v / a)
            } else {
                format!("{v:.7},NA")
            }
        } else {
            "NA,NA".to_owned()
        };
        println!("{line},{suffix}");
    }
}
