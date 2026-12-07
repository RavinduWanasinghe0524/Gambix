//! Position snapshots and standard-chess PGN replay.
use crate::{
    detect_check, detect_forks, detect_hanging_pieces, detect_pins, CheckEvidence, ForkEvidence,
    HangingPieceEvidence, PinEvidence,
};
use serde::Serialize;
use shakmaty::{
    fen::Fen, san::SanPlus, uci::UciMove, CastlingMode, Chess, EnPassantMode, Position,
};

#[derive(Serialize)]
pub struct Analysis {
    pub fen: String,
    pub turn: String,
    pub moves: Vec<String>,
    pub played: Option<String>,
    pub stalemate: bool,
    pub result: Option<String>,
    pub check: Option<CheckEvidence>,
    pub pins: Vec<PinEvidence>,
    pub forks: Vec<ForkEvidence>,
    pub hanging: Vec<HangingPieceEvidence>,
}

pub fn snapshot(pos: &Chess, played: Option<String>) -> Analysis {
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

pub fn import_pgn(text: &str) -> Result<Vec<Analysis>, String> {
    let mut reader = pgn_reader::BufferedReader::new_cursor(text.as_bytes());
    let mut game = GameImport::default();
    reader
        .read_game(&mut game)
        .map_err(|_| "Invalid PGN".to_string())?
        .ok_or_else(|| "Empty PGN".to_string())?;
    if game.too_long || game.moves.is_empty() {
        return Err("Import a game with 1–1024 half-moves.".to_string());
    }
    let mut pos = match game.start {
        None => Chess::default(),
        Some(fen) => Fen::from_ascii(&fen)
            .ok()
            .and_then(|f| f.into_position(CastlingMode::Standard).ok())
            .ok_or_else(|| "Invalid starting position".to_string())?,
    };
    let mut states = vec![snapshot(&pos, None)];
    for san in game.moves {
        let ply = states.len();
        let mv = san
            .san
            .to_move(&pos)
            .map_err(|_| format!("Illegal move {san} at half-move {ply}"))?;
        let played = SanPlus::from_move_and_play_unchecked(&mut pos, &mv).to_string();
        states.push(snapshot(&pos, Some(played)));
    }
    if let Some(result) = game.result {
        states.last_mut().unwrap().result = Some(result);
    }
    Ok(states)
}
