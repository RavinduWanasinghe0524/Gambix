use gambix::*;
use shakmaty::{fen::Fen, CastlingMode, Chess};

fn position(fen: &str) -> Chess {
    fen.parse::<Fen>()
        .unwrap()
        .into_position(CastlingMode::Standard)
        .unwrap()
}

#[test]
fn rook_and_bishop_deliver_double_check() {
    let p = position("4k3/8/8/1B6/8/8/8/K3R3 b - - 0 1");
    let check = detect_check(&p).unwrap();
    assert_eq!(check.checking_pieces, ["e1", "b5"]);
    assert!(check.is_double_check);
    assert!(!check.is_checkmate);
}

#[test]
fn bishop_pins_knight_to_king() {
    let pins = detect_pins(&position("4k3/8/2n5/1B6/8/8/8/4K3 b - - 0 1"));
    assert_eq!(pins.len(), 1);
    assert_eq!(pins[0].pinned_side, "black");
    assert_eq!(pins[0].pinned_square, "c6");
    assert_eq!(pins[0].pinner_square, "b5");
}

#[test]
fn knight_forks_two_rooks() {
    let p = position("7k/2r1r3/8/3N4/8/8/8/K7 w - - 0 1");
    let forks = detect_forks(&p);
    assert_eq!(forks.len(), 1);
    assert_eq!(forks[0].forked_squares, ["c7", "e7"]);
    assert!(!forks[0].attacks_king);
}

#[test]
fn hanging_piece_counts_defenders() {
    let p = position("4k3/8/3p4/4N3/8/8/8/4K3 w - - 0 1");
    let hanging = detect_hanging_pieces(&p);
    assert_eq!(hanging.len(), 1);
    assert_eq!(hanging[0].hanging_square, "e5");
    assert_eq!(
        (hanging[0].attacker_count, hanging[0].defender_count),
        (1, 0)
    );
}
