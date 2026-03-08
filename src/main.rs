use axum::{routing::get, Router};
use dotenv::dotenv;
use sqlx::mysql::MySqlPoolOptions;
use std::env;

mod api_handlers;

#[tokio::main]
async fn main() {
    dotenv().ok();
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL not found in .env");

    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("failed to connect to database");

    let app = Router::new()
        .route(
            "/users",
            get(api_handlers::get_users).post(api_handlers::create_user),
        )
        .route(
            "/users/:id",
            get(api_handlers::get_user)
                .put(api_handlers::update_user)
                .delete(api_handlers::delete_user),
        )
        .with_state(pool);


    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}