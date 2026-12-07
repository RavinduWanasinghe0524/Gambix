//! Board-grounded tactical evidence for standard chess.

pub mod analysis;

use serde::Serialize;
use shakmaty::{attacks, Bitboard, Chess, Color, Position, Role};

#[derive(Debug, Serialize)]
pub struct CheckEvidence {
    pub side_in_check: String,
    pub checking_pieces: Vec<String>,
    pub is_double_check: bool,
    pub is_checkmate: bool,
}

#[derive(Debug, Serialize)]
pub struct PinEvidence {
    pub pinned_side: String,
    pub pinned_square: String,
    pub pinner_square: String,
    pub shielded_square: String,
    pub is_absolute: bool,
}

#[derive(Debug, Serialize)]
pub struct ForkEvidence {
    pub forking_side: String,
    pub forking_square: String,
    pub forked_squares: Vec<String>,
    pub attacks_king: bool,
}

#[derive(Debug, Serialize)]
pub struct HangingPieceEvidence {
    pub hanging_side: String,
    pub hanging_square: String,
    pub piece_value_cp: u16,
    pub attacker_count: usize,
    pub defender_count: usize,
}

pub fn detect_check(pos: &Chess) -> Option<CheckEvidence> {
    let checkers = pos.checkers();
    checkers.any().then(|| CheckEvidence {
        side_in_check: pos.turn().to_string(),
        checking_pieces: checkers.into_iter().map(|s| s.to_string()).collect(),
        is_double_check: checkers.count() > 1,
        is_checkmate: pos.is_checkmate(),
    })
}

pub fn detect_pins(pos: &Chess) -> Vec<PinEvidence> {
    let board = pos.board();
    let mut pins = Vec::new();
    for side in [Color::White, Color::Black] {
        let king = board
            .king_of(side)
            .expect("standard chess position has a king");
        let sliders = (board.rooks() | board.bishops() | board.queens()) & board.by_color(!side);
        for pinner in sliders {
            let piece = board.piece_at(pinner).unwrap();
            if !attacks::attacks(pinner, piece, Bitboard::EMPTY).contains(king) {
                continue;
            }
            let blockers = attacks::between(pinner, king) & board.occupied();
            if let Some(pinned) = blockers.single_square() {
                if board.color_at(pinned) == Some(side) {
                    pins.push(PinEvidence {
                        pinned_side: side.to_string(),
                        pinned_square: pinned.to_string(),
                        pinner_square: pinner.to_string(),
                        shielded_square: king.to_string(),
                        is_absolute: true,
                    });
                }
            }
        }
    }
    pins
}

pub fn detect_forks(pos: &Chess) -> Vec<ForkEvidence> {
    let board = pos.board();
    let mut forks = Vec::new();
    for side in [Color::White, Color::Black] {
        for from in board.by_color(side) {
            let victims = board.attacks_from(from) & board.by_color(!side) & !board.pawns();
            if victims.count() >= 2 {
                forks.push(ForkEvidence {
                    forking_side: side.to_string(),
                    forking_square: from.to_string(),
                    forked_squares: victims.into_iter().map(|s| s.to_string()).collect(),
                    attacks_king: (victims & board.kings()).any(),
                });
            }
        }
    }
    forks
}

pub fn detect_hanging_pieces(pos: &Chess) -> Vec<HangingPieceEvidence> {
    let board = pos.board();
    let mut hanging = Vec::new();
    for square in board.occupied() & !board.kings() {
        let piece = board.piece_at(square).unwrap();
        let count = |side| board.attacks_to(square, side, board.occupied()).count();
        let attacker_count = count(!piece.color);
        let defender_count = count(piece.color);
        if attacker_count > defender_count {
            hanging.push(HangingPieceEvidence {
                hanging_side: piece.color.to_string(),
                hanging_square: square.to_string(),
                piece_value_cp: match piece.role {
                    Role::Pawn => 100,
                    Role::Knight | Role::Bishop => 300,
                    Role::Rook => 500,
                    Role::Queen => 900,
                    Role::King => unreachable!(),
                },
                attacker_count,
                defender_count,
            });
        }
    }
    hanging
}
