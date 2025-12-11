use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use thiserror::Error;
use tower_http::services::{ServeDir, ServeFile};

#[derive(Clone)]
struct AppState {
    flag: String,
}

#[derive(Serialize, Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
    is_admin: bool,
}

#[derive(Serialize,Deserialize)]
struct Login{
    username: String,
    password: String,
}

#[tokio::main]
async fn main() {
    let state = AppState{
        flag: "flag{broken_access_control}".to_string(),
    };

    let serve_dir = ServeDir::new("static")
        .not_found_service(ServeFile::new("static/index.html"));

    let app = Router::new()
        .route("/login", post(login))
        .route("/start_login", post(start_login))
        .with_state(state)
        .nest_service("/", serve_dir);

    let addr = SocketAddr::from(([127,0,0,1],3000));
    println!("Listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener,app).await.unwrap();
}

async fn login(State(_state): State<AppState>, Json(body): Json<LoginRequest>) -> String{
    if body.is_admin {
        return format!("Welcome admin {}, here is your flag {}",body.username, _state.flag);
    };
    format!("Welcome {}",body.username)
}

async fn start_login(State(_state): State<AppState>, Json(body): Json<Login>) -> Json<LoginRequest> {
    Json(LoginRequest {
        username: body.username,
        password: body.password,
        is_admin: false,
    })
}