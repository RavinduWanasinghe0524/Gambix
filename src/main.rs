mod server;
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn pgn_import_skips_variations_and_preserves_checkmate() {
        let Json(line) = import_game("1. f3 e5 (1... d5) 2. g4 Qh4# 0-1".into())
            .await
            .unwrap();
        assert_eq!(line.len(), 5);
        assert_eq!(line[2].played.as_deref(), Some("e5"));
        assert!(line[4].check.as_ref().unwrap().is_checkmate);
    }

    #[tokio::test]
    async fn invalid_pgn_move_is_rejected() {
        assert!(import_game("1. e5 *".into()).await.is_err());
    }

    #[test]
    fn engine_line_extracts_score_and_variation() {
        let mut line = EngineLine::default();
        line.update("info depth 14 score mate -2 nodes 2124 pv e1e2 d5d2");
        assert_eq!(line.depth, Some(14));
        assert_eq!(line.score, Some(-2));
        assert_eq!(line.score_unit.as_deref(), Some("mate"));
        assert_eq!(line.variation, ["e1e2", "d5d2"]);
    }
}
use axum::{extract::Query, http::StatusCode, response::Html, routing::get, Json, Router};
use gambix::*;
use serde::{Deserialize, Serialize};
use shakmaty::{
    fen::Fen, san::SanPlus, uci::UciMove, CastlingMode, Chess, EnPassantMode, Position,
};

#[derive(Deserialize)]
struct Request {
    fen: Option<String>,
    play: Option<String>,
    think_ms: Option<u32>,
}

fn position(req: &Request) -> Result<Chess, (StatusCode, String)> {
    let Some(fen) = &req.fen else {
        return Ok(Chess::default());
    };
    fen.parse::<Fen>()
        .ok()
        .and_then(|fen| fen.into_position(CastlingMode::Standard).ok())
        .ok_or((
            StatusCode::BAD_REQUEST,
            "Enter a legal standard-chess FEN.".into(),
        ))
}

#[derive(Serialize)]
struct Analysis {
    fen: String,
    turn: String,
    moves: Vec<String>,
    played: Option<String>,
    stalemate: bool,
    result: Option<String>,
    check: Option<CheckEvidence>,
    pins: Vec<PinEvidence>,
    forks: Vec<ForkEvidence>,
    hanging: Vec<HangingPieceEvidence>,
}

async fn analyze(Query(req): Query<Request>) -> Result<Json<Analysis>, (StatusCode, String)> {
    let mut pos = position(&req)?;
    let mut played = None;
    if let Some(uci) = req.play {
        let mv = uci
            .parse::<UciMove>()
            .ok()
            .and_then(|m| m.to_move(&pos).ok())
            .ok_or((StatusCode::BAD_REQUEST, "Illegal move.".into()))?;
        played = Some(SanPlus::from_move(pos.clone(), &mv).to_string());
        pos.play_unchecked(&mv);
    }
    Ok(Json(snapshot(&pos, played)))
}

fn snapshot(pos: &Chess, played: Option<String>) -> Analysis {
    Analysis {
        fen: Fen::from_position(pos.clone(), EnPassantMode::Legal).to_string(),
        turn: pos.turn().to_string(),
        moves: pos
            .legal_moves()
            .iter()
            .map(|m| UciMove::from_move(m, CastlingMode::Standard).to_string())
            .collect(),
        played,
        stalemate: pos.is_stalemate(),
        result: pos.outcome().map(|outcome| outcome.to_string()),
        check: detect_check(pos),
        pins: detect_pins(pos),
        forks: detect_forks(pos),
        hanging: detect_hanging_pieces(pos),
    }
}

#[derive(Default)]
struct GameImport {
    result: Option<String>,
    start: Option<Vec<u8>>,
    moves: Vec<SanPlus>,
    too_long: bool,
}

impl pgn_reader::Visitor for GameImport {
    type Result = ();
    fn header(&mut self, key: &[u8], value: pgn_reader::RawHeader<'_>) {
        if key == b"FEN" {
            self.start = Some(value.as_bytes().to_vec());
        }
    }
    fn san(&mut self, san: SanPlus) {
        if self.moves.len() < 1024 {
            self.moves.push(san);
        } else {
            self.too_long = true;
        }
    }
    fn outcome(&mut self, outcome: Option<shakmaty::Outcome>) {
        self.result = outcome.map(|outcome| outcome.to_string());
    }
    fn begin_variation(&mut self) -> pgn_reader::Skip {
        pgn_reader::Skip(true)
    }
    fn end_game(&mut self) {}
}

async fn import_game(text: String) -> Result<Json<Vec<Analysis>>, (StatusCode, String)> {
    let invalid = |s: &str| (StatusCode::BAD_REQUEST, s.to_string());
    let mut reader = pgn_reader::BufferedReader::new_cursor(text.as_bytes());
    let mut game = GameImport::default();
    reader
        .read_game(&mut game)
        .map_err(|_| invalid("Invalid PGN"))?
        .ok_or_else(|| invalid("Empty PGN"))?;
    if game.too_long || game.moves.is_empty() {
        return Err(invalid("Import a game with 1–1024 half-moves."));
    }
    let mut pos = match game.start {
        None => Chess::default(),
        Some(fen) => Fen::from_ascii(&fen)
            .ok()
            .and_then(|f| f.into_position(CastlingMode::Standard).ok())
            .ok_or_else(|| invalid("Invalid starting position"))?,
    };
    let mut states = vec![snapshot(&pos, None)];
    for san in game.moves {
        let mv = san.san.to_move(&pos).map_err(|_| {
            invalid(&format!(
                "Illegal move {} at half-move {}",
                san,
                states.len()
            ))
        })?;
        let played = SanPlus::from_move_and_play_unchecked(&mut pos, &mv).to_string();
        states.push(snapshot(&pos, Some(played)));
    }
    if let Some(result) = game.result {
        states.last_mut().unwrap().result = Some(result);
    }
    Ok(Json(states))
}

#[derive(Default, Serialize)]
struct EngineLine {
    best_move: String,
    depth: Option<u32>,
    score: Option<i32>,
    score_unit: Option<String>,
    variation: Vec<String>,
}

impl EngineLine {
    fn update(&mut self, line: &str) {
        let words: Vec<_> = line.split_whitespace().collect();
        let Some(pv) = words.iter().position(|w| *w == "pv") else {
            return;
        };
        let Some(score) = words.iter().position(|w| *w == "score") else {
            return;
        };
        self.depth = words
            .windows(2)
            .find(|w| w[0] == "depth")
            .and_then(|w| w[1].parse().ok());
        self.score_unit = words.get(score + 1).map(|s| s.to_string());
        self.score = words.get(score + 2).and_then(|s| s.parse().ok());
        self.variation = words[pv + 1..]
            .iter()
            .take(8)
            .map(|s| s.to_string())
            .collect();
    }
}

async fn engine(Query(req): Query<Request>) -> Result<Json<EngineLine>, (StatusCode, String)> {
    use std::process::Stdio;
    use tokio::{
        io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
        process::Command,
        time::{timeout, Duration},
    };
    let fen = Fen::from_position(position(&req)?, EnPassantMode::Legal);
    let think_ms = req.think_ms.unwrap_or(1000).clamp(100, 8000);
    static ENGINE_SLOTS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(2);
    let _slot = ENGINE_SLOTS.try_acquire().map_err(|_| {
        (
            StatusCode::TOO_MANY_REQUESTS,
            "Both analysis slots are busy. Try again shortly.".to_string(),
        )
    })?;
    let mut child =
        Command::new(std::env::var_os("STOCKFISH_PATH").unwrap_or_else(|| "stockfish".into()))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| {
                (
                    StatusCode::SERVICE_UNAVAILABLE,
                    "Install Stockfish and set STOCKFISH_PATH to its executable.".into(),
                )
            })?;
    let mut stdin = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let result = timeout(Duration::from_secs(12), async {
        stdin.write_all(b"uci\n").await?;
        let mut analysis = EngineLine::default();
        while let Some(line) = lines.next_line().await? {
            if line == "uciok" {
                stdin.write_all(b"isready\n").await?;
            }
            if line == "readyok" {
                stdin
                    .write_all(format!("position fen {fen}\ngo movetime {think_ms}\n").as_bytes())
                    .await?;
            }
            if line.starts_with("info ") {
                analysis.update(&line);
            }
            if let Some(best) = line.strip_prefix("bestmove ") {
                analysis.best_move = best
                    .split_whitespace()
                    .next()
                    .unwrap_or("(none)")
                    .to_string();
                return Ok(Json(analysis));
            }
        }
        Err(std::io::Error::other("engine exited"))
    })
    .await;
    result.ok().and_then(Result::ok).ok_or((
        StatusCode::BAD_GATEWAY,
        "Stockfish did not return a move.".into(),
    ))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new()
        .merge(server::rooms::routes())
        .route(
            "/",
            get(|| async { Html(include_str!("../web/board.html")) }),
        )
        .route("/analysis", get(analyze))
        .route("/engine", get(engine))
        .route(
            "/import",
            axum::routing::post(import_game)
                .layer(axum::extract::DefaultBodyLimit::max(256 * 1024)),
        );
    let address = std::env::var("GAMBIX_BIND").unwrap_or_else(|_| "127.0.0.1:7878".into());
    let listener = tokio::net::TcpListener::bind(&address).await?;
    println!("Gambix is running at http://{}", listener.local_addr()?);
    axum::serve(listener, app).await
}
