use axum::{Extension, Json, http::StatusCode, response::IntoResponse};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::db::game_queries;

pub async fn create_game(
    Extension(db_pool): Extension<Pool<Postgres>>,
    Json(data): Json<CreateGame>,
) -> Result<impl IntoResponse, StatusCode> {
    let player_name = data.player_name;
    let game_code = generate_game_code();
    let Ok(Some(game_id)) = game_queries::create_game(&db_pool, game_code).await else {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    };
    let Ok(player_id) = game_queries::join_game(&db_pool, &player_name, &game_id).await else {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    };

    Ok((
        StatusCode::CREATED,
        Json(CreateGameResponse {
            player_name,
            game_id,
            code: game_code,
            player_id,
        }),
    ))
}

#[derive(Debug, Deserialize)]
pub struct CreateGame {
    pub player_name: String,
}

#[derive(Debug, Serialize)]
pub struct CreateGameResponse {
    pub player_name: String,
    pub game_id: Uuid,
    pub code: i32,
    pub player_id: Uuid,
}

fn generate_game_code() -> i32 {
    let mut rng = rand::rng();
    let code = rng.random_range(1000..10000);

    code
}
