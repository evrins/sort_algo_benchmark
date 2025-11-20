use tabled::settings::Style;
use tabled::{Table, Tabled};

#[derive(Tabled)]
struct BenchResult {
    #[tabled(rename = "Lang")]
    lang: &'static str,
    #[tabled(rename = "Algo")]
    algo: &'static str,
    #[tabled(rename = "Avg in us")]
    avg: f64,
    #[tabled(rename = "Compare to Rust")]
    comparison: f64,
}

fn main() {
    let base_avg = 0.082475;
    let mut results: Vec<BenchResult> = vec![
        BenchResult {
            lang: "Rust",
            algo: "quick-sort",
            avg: 0.082475,
            comparison: 0.0,
        },
        BenchResult {
            lang: "Java",
            algo: "quick-sort",
            avg: 0.0410,
            comparison: 0.0,
        },
        BenchResult {
            lang: "Cpp",
            algo: "quick-sort",
            avg: 0.0632,
            comparison: 0.0,
        },
        BenchResult {
            lang: "Go",
            algo: "quick-sort",
            avg: 0.0516,
            comparison: 0.0,
        },
        BenchResult {
            lang: "Python",
            algo: "quick-sort",
            avg: 1.7591,
            comparison: 0.0,
        },
        BenchResult {
            lang: "Js",
            algo: "quick-sort",
            avg: 0.091706291,
            comparison: 0.0,
        },
    ];

    let n = results.len();
    for i in 0..n {
        results[i].comparison = results[i].avg / base_avg;
    }

    let mut table = Table::new(results);
    table.with(Style::modern());
    println!("{}", table);
}
