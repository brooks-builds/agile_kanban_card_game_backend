use crate::db::game_queries;
use axum::{Extension, Json, extract::Path, http::StatusCode, response::IntoResponse};
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

pub async fn join_game(
    Extension(pool): Extension<Pool<Postgres>>,
    Path(game_code): Path<i32>,
    Json(body): Json<JoinGameBody>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let game = match game_queries::find_game(&pool, game_code).await {
        Ok(Some(game)) => game,
        Ok(None) => {
            return Err((
                StatusCode::INSUFFICIENT_STORAGE,
                "Cannot find game with given code".to_owned(),
            ));
        }
        Err(error) => return Err((StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))),
    };

    match game_queries::join_game(&pool, &body.player_name, &game.game_id).await {
        Ok(player_id) => Ok((StatusCode::CREATED, Json(JoinGameResponse { player_id }))),
        Err(error) => Err((StatusCode::INTERNAL_SERVER_ERROR, format!("{error:?}"))),
    }
}

#[derive(Debug, Deserialize)]
pub struct JoinGameBody {
    pub player_name: String,
}

#[derive(Debug, Serialize)]
pub struct JoinGameResponse {
    pub player_id: Uuid,
}
