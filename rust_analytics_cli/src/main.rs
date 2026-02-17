use actix_files as fs;
use actix_web::{post, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use csv::ReaderBuilder;

#[derive(Deserialize)]
struct AnalyzeRequest {
    column: usize,
    filter: Option<String>,
}

#[derive(Serialize)]
struct AnalyzeResponse {
    mean: f64,
    median: f64,
    min: f64,
    max: f64,
    std_dev: f64,
    count: usize,
}

#[post("/analyze")]
async fn analyze(
    web::Query(form): web::Query<AnalyzeRequest>,
    payload: web::Bytes,
) -> impl Responder {
    let reader = Cursor::new(&payload);
    let mut rdr = ReaderBuilder::new()
        .has_headers(true)
        .from_reader(reader);

    let mut values: Vec<f64> = Vec::new();

    for result in rdr.records() {
        let record = result.unwrap();
        let value: f64 = record[form.column].parse().unwrap();

        // filter
        if let Some(ref cond) = form.filter {
            if !passes_filter(value, cond) {
                continue;
            }
        }

        values.push(value);
    }

    if values.is_empty() {
        return HttpResponse::Ok().json("No data after filtering");
    }

    let count = values.len();
    let sum: f64 = values.iter().sum();
    let mean = sum / count as f64;

    let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

    let mut sorted = values.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = if count % 2 == 0 {
        (sorted[count / 2 - 1] + sorted[count / 2]) / 2.0
    } else {
        sorted[count / 2]
    };

    let variance: f64 = values
        .iter()
        .map(|v| {
            let diff = mean - *v;
            diff * diff
        })
        .sum::<f64>()
        / count as f64;

    let std_dev = variance.sqrt();

    HttpResponse::Ok().json(AnalyzeResponse {
        mean,
        median,
        min,
        max,
        std_dev,
        count,
    })
}

fn passes_filter(value: f64, condition: &str) -> bool {
    if condition.starts_with('>') {
        let threshold: f64 = condition[1..].parse().unwrap();
        value > threshold
    } else if condition.starts_with('<') {
        let threshold: f64 = condition[1..].parse().unwrap();
        value < threshold
    } else if condition.starts_with('=') {
        let threshold: f64 = condition[1..].parse().unwrap();
        value == threshold
    } else {
        true
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Server running on http://localhost:8080");
    HttpServer::new(|| {
        App::new()
            .service(analyze)
            .service(fs::Files::new("/", "./static").index_file("index.html"))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
