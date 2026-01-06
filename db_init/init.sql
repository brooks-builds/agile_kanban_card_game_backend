CREATE TABLE IF NOT EXISTS agile_game (
    game_id  UUID PRIMARY KEY DEFAULT uuidv4(),
    code     INT NOT NULL
);

CREATE TABLE IF NOT EXISTS game_player (
    id  UUID PRIMARY KEY DEFAULT uuidv4(),
    game_id  UUID NOT NULL REFERENCES agile_game(game_id),
    player_name  VARCHAR(255) NOT NULL
);
