# Gambix
Gambix is a chess analysis project that combines Stockfish recommendations with
rule-based tactical evidence from the board.

## Run the Rust analysis board

See the [project structure](docs/PROJECT_STRUCTURE.md) for the Rust and web files
and the [website task list](WEBSITE_TASKS.md) for the web-first release plan.

From the repository root, run `cargo run --release` and open <http://127.0.0.1:7878>.
The Rust app runs independently of the Python package. Select a piece and a
highlighted destination to play. Paste a FEN to analyze a different position.
Use Back and Forward to review the line, or play a different move to replace
the continuation. The history lasts for the current page session.

For engine analysis, install Stockfish and make its executable available as
`stockfish` on PATH, or set `STOCKFISH_PATH` before starting Gambix.
For example, in PowerShell:

```powershell
$env:STOCKFISH_PATH = 'C:\Tools\Stockfish\stockfish.exe'
cargo run --release
```

**Ask Stockfish** requests a one-, three-, or eight-second search. The panel shows the best move,
evaluation from the moving side’s perspective, search depth and principal
variation in coordinate notation. **Stockfish plays Black** enables automatic
replies. **Start puzzle** offers mate-in-one, royal-fork and absolute-pin
exercises. The board checks your move against the resulting tactical evidence.

Paste a game exported from Lichess or Chess.com under **Import game** to
replay its main line. Comments and variations are skipped. **Review moves**
compares each played move up to the selected position with a fresh Stockfish
search. **Export PGN** saves the selected line.

**Create game** opens an unrated two-player room. Send the Black invite link
to the second player. Each link grants control of its seat. Rooms live in
server memory and expire after 24 hours without a move. For play across your
LAN, set `GAMBIX_BIND` to your LAN IP and port (for example
`192.168.1.10:7878`) and open the app using that same address before
creating the invite. The default loopback address supports two local tabs.
**Find opponent** pairs two active visitors on the same server for an
unrated game. Leave the tab open while waiting.

The Rust library exposes `detect_check`, `detect_pins`, `detect_forks`, and
`detect_hanging_pieces` over standard `shakmaty::Chess` positions.
Hanging-piece evidence counts attackers and defenders. Use `cargo test` to
run the Rust tests. Graph-neural explanations remain a research goal.
