//! Temporary two-player games. Each seat has its own unguessable bearer token.
use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use serde::{Deserialize, Serialize};
use shakmaty::{fen::Fen, san::SanPlus, uci::UciMove, Chess, Color, EnPassantMode, Position};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

struct Room {
    waiting: bool,
    pos: Chess,
    seats: [String; 2],
    moves: Vec<String>,
    updated: Instant,
}
type Rooms = Arc<Mutex<HashMap<String, Room>>>;
type Error = (StatusCode, &'static str);

#[derive(Serialize)]
struct Invitation {
    id: String,
    white: String,
    black: String,
}

fn token() -> Result<String, Error> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Random generator unavailable",
        )
    })?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

async fn create(State(state): State<Rooms>) -> Result<Json<Invitation>, Error> {
    Ok(Json(new_room(&mut state.lock().unwrap(), false)?))
}

fn new_room(rooms: &mut HashMap<String, Room>, waiting: bool) -> Result<Invitation, Error> {
    let invite = Invitation {
        id: token()?,
        white: token()?,
        black: token()?,
    };
    rooms.retain(|_, room| room.updated.elapsed() < Duration::from_secs(86400));
    if rooms.len() >= 256 {
        return Err((StatusCode::SERVICE_UNAVAILABLE, "Room limit reached"));
    }
    rooms.insert(
        invite.id.clone(),
        Room {
            waiting,
            pos: Chess::default(),
            seats: [invite.white.clone(), invite.black.clone()],
            moves: vec![],
            updated: Instant::now(),
        },
    );
    Ok(invite)
}

#[derive(Serialize)]
struct Seat {
    id: String,
    seat: String,
}

async fn match_player(State(state): State<Rooms>) -> Result<Json<Seat>, Error> {
    let mut rooms = state.lock().unwrap();
    if let Some((id, room)) = rooms
        .iter_mut()
        .find(|(_, r)| r.waiting && r.updated.elapsed() < Duration::from_secs(15))
    {
        room.waiting = false;
        room.updated = Instant::now();
        return Ok(Json(Seat {
            id: id.clone(),
            seat: room.seats[1].clone(),
        }));
    }
    let invite = new_room(&mut rooms, true)?;
    Ok(Json(Seat {
        id: invite.id,
        seat: invite.white,
    }))
}

#[derive(Deserialize)]
struct RoomRequest {
    id: String,
    seat: String,
    play: Option<String>,
    ply: Option<usize>,
}
#[derive(Serialize)]
struct Snapshot {
    waiting: bool,
    fen: String,
    side: String,
    moves: Vec<String>,
}

async fn access(
    State(state): State<Rooms>,
    Json(req): Json<RoomRequest>,
) -> Result<Json<Snapshot>, Error> {
    let mut rooms = state.lock().unwrap();
    let missing = (StatusCode::NOT_FOUND, "Room unavailable");
    let room = rooms.get_mut(&req.id).ok_or(missing)?;
    if room.updated.elapsed() >= Duration::from_secs(86400) {
        return Err(missing);
    }
    let side = if req.seat == room.seats[0] {
        Color::White
    } else if req.seat == room.seats[1] {
        Color::Black
    } else {
        return Err(missing);
    };
    if let Some(uci) = req.play {
        if room.waiting {
            return Err((StatusCode::CONFLICT, "Waiting for an opponent"));
        }
        if room.pos.turn() != side || req.ply != Some(room.moves.len()) {
            return Err((
                StatusCode::CONFLICT,
                "The position changed. Refresh the room.",
            ));
        }
        let mv = uci
            .parse::<UciMove>()
            .ok()
            .and_then(|m| m.to_move(&room.pos).ok())
            .ok_or((StatusCode::BAD_REQUEST, "Illegal move"))?;
        let san = SanPlus::from_move_and_play_unchecked(&mut room.pos, &mv);
        room.moves.push(san.to_string());
        room.updated = Instant::now();
    }
    if room.waiting {
        room.updated = Instant::now();
    }
    Ok(Json(Snapshot {
        waiting: room.waiting,
        fen: Fen::from_position(room.pos.clone(), EnPassantMode::Legal).to_string(),
        side: side.to_string(),
        moves: room.moves.clone(),
    }))
}

pub fn routes() -> Router {
    Router::new()
        .route("/rooms/new", post(create))
        .route("/rooms/match", post(match_player))
        .route("/rooms/position", post(access))
        .with_state(Rooms::default())
}
