use crate::db::game_queries::get_players_in_lobby;
use axum::{
    Extension,
    extract::Path,
    response::{
        Sse,
        sse::{Event, KeepAlive},
    },
};
use futures_util::{Stream, stream};
use std::time::Duration;
use tokio_stream::StreamExt;

pub async fn get_lobby(
    Path(game_code): Path<i32>,
    Extension(pool): Extension<sqlx::Pool<sqlx::Postgres>>,
) -> Sse<impl Stream<Item = Result<Event, axum::Error>>> {
    let stream = stream::unfold((game_code, pool), |(game_code, pool)| async move {
        let agile_game = get_players_in_lobby(&pool, game_code).await.unwrap();
        Some((Event::default().json_data(agile_game), (game_code, pool)))
    })
    .throttle(Duration::from_secs(1));

    Sse::new(stream).keep_alive(KeepAlive::default())
}
