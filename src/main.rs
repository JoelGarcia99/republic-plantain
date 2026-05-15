use axum::Router;
use tower_http::cors::{Any, CorsLayer};

mod controllers;
mod entities;
mod dtos;

#[tokio::main]
async fn main() {
    // inicializando datos
    controllers::carrito::inicializar().await;

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .nest("/api", controllers::carrito::build_routes())
        .layer(cors);

    tracing::info!("Successfully spawned background consumers.");

    // // NOTE: CORS are not needed here since Krakend is already handling it for us
    //
    tracing::info!("Listening on 0.0.0.0:8080");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
