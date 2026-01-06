mod create_game;
mod get_lobby;
pub mod healthcheck;
mod join_game;

use axum::{
    Extension, Router,
    routing::{get, post},
};
use sqlx::{Pool, Postgres};
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;

use crate::routes::{
    create_game::create_game, get_lobby::get_lobby, healthcheck::healthcheck, join_game::join_game,
};

pub fn create_routes(db_pool: Pool<Postgres>) -> Router {
    let router = Router::new()
        .route("/healthcheck", get(healthcheck))
        .route("/games", post(create_game))
        .route("/games/{game_code}", post(join_game))
        .route("/games/{game_code}/lobby", get(get_lobby))
        .layer(Extension(db_pool))
        .layer(ServiceBuilder::new().layer(TraceLayer::new_for_http()));

    Router::new().nest("/api", router)
}
