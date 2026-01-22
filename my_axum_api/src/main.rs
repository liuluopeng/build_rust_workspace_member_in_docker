use axum::{extract::Json, http::HeaderName, routing::post, Router};
use common_type::{RequestStruct, ResponseStruct};
use serde_json::json;
use tower_http::{
    cors::{Any, CorsLayer},
    services::ServeDir,
    trace::TraceLayer,
};
use tracing::{debug, error, info};

async fn handle_request(Json(req): Json<RequestStruct>) -> Json<ResponseStruct> {
    info!(
        "Received API request: name={}, value={}",
        req.name, req.value
    );
    debug!("Processing request data: {:?}", req);

    let response = ResponseStruct {
        status: "success".to_string(),
        message: format!("Received request: {} with value {}", req.name, req.value),
        data: Some(json!({
            "received_name": req.name,
            "received_value": req.value,
            "processed_value": req.value * 2
        })),
    };

    info!("Request processed successfully, sending response");
    debug!("Response data: {:?}", response);

    Json(response)
}

#[tokio::main]
async fn main() {
    // 初始化tracing日志系统
    tracing_subscriber::fmt::init();

    info!("Starting axum API server...");

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(vec![
            axum::http::header::AUTHORIZATION,
            axum::http::header::ACCEPT,
            axum::http::header::CONTENT_TYPE,
            HeaderName::from_static("depth"),
            HeaderName::from_static("destination"),
            HeaderName::from_static("overwrite"),
            HeaderName::from_static("token"),
        ])
        .expose_headers(vec![
            axum::http::header::AUTHORIZATION,
            axum::http::header::CONTENT_TYPE,
        ]);

    debug!("CORS configuration completed");

    let app = Router::new()
        .route("/api/process", post(handle_request))
        .fallback_service(ServeDir::new("static"))
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    info!("Router configured with API endpoints");

    match tokio::net::TcpListener::bind("0.0.0.0:3000").await {
        Ok(listener) => {
            info!("Server bound to 0.0.0.0:3000");
            info!("Server starting to serve requests...");

            if let Err(e) = axum::serve(listener, app).await {
                error!("Server error: {:?}", e);
            }
        }
        Err(e) => {
            error!("Failed to bind server: {:?}", e);
        }
    }
}
