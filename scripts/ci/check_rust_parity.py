"""Compare the Rust analysis endpoint with the Python chess reference."""

from __future__ import annotations

import argparse
import json
import os
import random
import subprocess
from collections.abc import Iterator
from pathlib import Path
from urllib.parse import urlencode
from urllib.request import urlopen

import chess

from gambix.symbolic import (
    detect_check,
    detect_forks,
    detect_hanging_pieces,
    detect_pins,
)

FIXTURES = {
    "castling": "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1",
    "en passant": "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2",
    "promotion": "4k3/P7/8/8/8/8/8/4K3 w - - 0 1",
    "double check": "4k3/8/8/1B6/8/8/8/K3R3 b - - 0 1",
    "checkmate": "7k/6Q1/6K1/8/8/8/8/8 b - - 0 1",
    "stalemate": "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1",
}


def positions() -> Iterator[tuple[str, chess.Board]]:
    for name, fen in FIXTURES.items():
        yield name, chess.Board(fen)

    rng = random.Random(73)
    seen: set[str] = set()
    for game in range(1, 5):
        board = chess.Board()
        for ply in range(40):
            # Use move coordinates instead of python-chess generator order.
            moves = sorted(board.legal_moves, key=chess.Move.uci)
            if not moves:
                break
            position_key = " ".join(board.fen().split()[:4])
            if position_key not in seen:
                seen.add(position_key)
                yield f"game {game}, ply {ply}", board
            board.push(rng.choice(moves))


def compare(url: str, name: str, board: chess.Board) -> None:
    fen = board.fen()
    assert board.is_valid(), f"{name}: invalid reference position {fen}"
    with urlopen(f"{url}/analysis?{urlencode({'fen': fen})}", timeout=5) as response:
        actual = json.load(response)

    check = detect_check(board)
    expected = {
        "fen": fen,
        "turn": "white" if board.turn else "black",
        "moves": sorted(move.uci() for move in board.legal_moves),
        "stalemate": board.is_stalemate(),
        "check": check.model_dump() if check else None,
        "pins": [item.model_dump() for item in detect_pins(board)],
        "forks": [item.model_dump() for item in detect_forks(board)],
        "hanging": [item.model_dump() for item in detect_hanging_pieces(board)],
    }
    actual["moves"].sort()
    for key, value in expected.items():
        assert actual[key] == value, (
            f"{name} ({fen}), {key}\nPython: {value}\nRust: {actual[key]}"
        )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    binary = parser.parse_args().binary.resolve(strict=True)
    with subprocess.Popen(
        [str(binary)],
        env={**os.environ, "GAMBIX_BIND": "127.0.0.1:0"},
        stdout=subprocess.PIPE,
        text=True,
    ) as process:
        try:
            assert process.stdout is not None
            prefix = "Gambix is running at "
            startup = process.stdout.readline().strip()
            if not startup.startswith(prefix):
                raise RuntimeError(f"Could not start Gambix: {startup!r}")
            url = startup.removeprefix(prefix)
            count = 0
            for name, board in positions():
                compare(url, name, board)
                count += 1
            assert count >= 120, f"Expected at least 120 positions, got {count}"
            print(f"Rust matched Python on {count} chess positions.")
        finally:
            process.terminate()


if __name__ == "__main__":
    main()
