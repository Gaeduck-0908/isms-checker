mod controls;
mod models;
mod report;

use axum::{
    Router,
    extract::Json,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use models::CheckRequest;
use rust_embed::RustEmbed;

// static 파일을 바이너리에 통째로 박아넣음.
#[derive(RustEmbed)]
#[folder = "static/"]
struct Asset;

async fn serve_static(path: &str) -> Response {
    let path = if path.is_empty() { "index.html" } else { path };
    match Asset::get(path) {
        Some(content) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, mime.as_ref())],
                content.data.to_vec(),
            ).into_response()
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn index() -> Response {
    serve_static("index.html").await
}

async fn static_handler(uri: axum::http::Uri) -> Response {
    serve_static(uri.path().trim_start_matches('/')).await
}

async fn get_controls() -> Json<Vec<controls::Domain>> {
    Json(controls::all_domains())
}

async fn submit_check(Json(req): Json<CheckRequest>) -> Response {
    let md = report::generate_markdown(&req);
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/markdown; charset=utf-8"),
         (header::CONTENT_DISPOSITION, "attachment; filename=\"isms-p-report.md\"")],
        md,
    ).into_response()
}

// one thing to watch out for: 0.0.0.0으로 바인딩해야 docker 안에서도 접근 가능.
// 127.0.0.1로 하면 컨테이너 밖에서 못 들어옴.
#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(index))
        .route("/api/controls", get(get_controls))
        .route("/api/check", post(submit_check))
        .fallback(get(static_handler));

    let addr = "0.0.0.0:8080";
    println!("ISMS-P Checker running at http://localhost:8080");
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
