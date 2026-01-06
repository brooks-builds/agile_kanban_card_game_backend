use eyre::{Context, bail};
use serde::Serialize;
use sqlx::{Pool, Postgres, types::Uuid};

// Having the route handler create the code is easy for MVP, however this can cause collisions once we get enough games going
pub async fn create_game(pool: &Pool<Postgres>, code: i32) -> eyre::Result<Option<Uuid>> {
    let result = sqlx::query!(
        "INSERT INTO agile_game (code) VALUES ($1) RETURNING game_id",
        code
    )
    .fetch_optional(pool)
    .await?;

    Ok(result.map(|created_game| created_game.game_id))
}

pub async fn join_game(
    pool: &Pool<Postgres>,
    player_name: &str,
    game_id: &Uuid,
) -> eyre::Result<Uuid> {
    let result = sqlx::query!(
        "INSERT INTO game_player (game_id, player_name) VALUES ($1, $2) RETURNING id",
        game_id,
        player_name
    )
    .fetch_optional(pool)
    .await?;

    let Some(player_id) = result else {
        bail!("Did not create the game");
    };

    Ok(player_id.id)
}

#[derive(Debug, Serialize)]
pub struct AgileGameWithPlayers {
    pub game_id: uuid::Uuid,
    pub code: i32,
    pub player_name: String,
}

pub async fn find_game(
    pool: &Pool<Postgres>,
    game_code: i32,
) -> eyre::Result<Option<AgileGameWithPlayers>> {
    sqlx::query_as!(
        AgileGameWithPlayers,
        "SELECT ag.game_id, ag.code, gp.player_name FROM agile_game ag JOIN game_player gp on gp.game_id = ag.game_id WHERE ag.code = $1",
        game_code
    )
    .fetch_optional(pool)
    .await
    .context("finding agile game in database")
}

#[derive(Debug, Serialize)]
pub struct PlayerInLobby {
    pub player_name: String,
}

pub async fn get_players_in_lobby(
    pool: &Pool<Postgres>,
    game_code: i32,
) -> eyre::Result<Vec<PlayerInLobby>> {
    sqlx::query_as!(PlayerInLobby, "SELECT gp.player_name FROM game_player gp JOIN agile_game ag ON ag.game_id = gp.game_id WHERE ag.code = $1", game_code).fetch_all(pool).await.context("getting all players in the lobby")
}
