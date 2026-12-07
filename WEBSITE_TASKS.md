# Gambix website task list

## First release

A player can open a public HTTPS link on a phone or computer, import a game, replay a critical move, and see what Stockfish recommends alongside tactical evidence from the board. The first release succeeds when a new player can do that without installing anything or creating an account.

Gambix application code will use Rust. Stockfish will run as a separate engine. The existing Python detectors serve as a reference during migration. Native app packaging follows the web launch.

## Starting point

The working tree contains a Rust tactical library, an HTTP service, a browser-board prototype, PGN and FEN handling, a Stockfish adapter, practice exercises, and in-memory multiplayer rooms. The prototype currently uses handwritten browser JavaScript. The existing Python suite passed all 86 tests. Rust build verification, browser acceptance tests, and public deployment are open.

## 1. Establish a reproducible Rust build

- [x] Organize the Rust library, server modules, and web files. Document their locations in [Project structure](docs/PROJECT_STRUCTURE.md).
- [x] Build the checked-in lockfile from a fresh environment and run the Rust tests in CI.
- [ ] Compare checks, pins, forks, hanging pieces, and legal moves against the Python reference on at least 120 reproducible positions. Include castling, en passant, promotion, double check, checkmate, and stalemate fixtures.
- [ ] Separate reusable chess logic from HTTP handlers and presentation so a later native app can call the same library.

**Done when** a fresh checkout passes the build and parity checks without relying on a developer's temporary toolchain.

## 2. Deliver the Rust web board

- [ ] Replace the prototype's handwritten JavaScript with Rust-driven board interactions. Keep the interface usable with touch, keyboard, and a screen reader.
- [ ] Support legal destinations, promotion choice, board rotation, move history, navigation, and playing a different continuation.
- [ ] Support FEN setup and PGN main-line import and export. Show the offending move on invalid input and preserve the current analysis.
- [ ] Check mobile and desktop layouts, focus after a move, and navigation through an imported game.

**Done when** a player can import a game, replay it, branch at an earlier move, and export a PGN that reproduces the selected position.

## 3. Verify engine analysis and explanations

- [ ] Package a pinned Stockfish build and its required evaluation files. Expose search time, depth, score perspective, and principal variation.
- [ ] Explain checks, pins, forks, and exposed pieces using named pieces and board squares. Label attacker counts as a heuristic. Require a calculated line before claiming a forced material gain.
- [ ] Make game review cancellable, bound concurrent searches, and recover from engine timeouts.
- [ ] Evaluate explanations against a versioned set of annotated positions. Record incorrect claims and engine latency before making public accuracy or strength claims.

**Done when** a player can compare their move with an engine line, replay that line, and verify each tactical claim on the board.

## 4. Deploy the first public website

- [ ] Build a portable multi-stage container with the Rust server, web assets, Stockfish, and required license notices.
- [ ] Add health checks, request limits, analysis capacity limits, error logs, and a documented restart procedure.
- [ ] Select the hosting account, region, and spending limit. Deploy staging and measure response time, memory use, and engine throughput under simultaneous reviews.
- [ ] Configure HTTPS, run the release workflow from a separate device, and rehearse rollback to the previous image.
- [ ] Publish the production URL after staging passes. Record the deployed revision and operating cost.

**Done when** the public URL passes a fresh-browser test from game import through engine review, survives a restart, and has a tested rollback.

## 5. Expand the live website

- [ ] **Practice.** Build a licensed puzzle collection with verified solutions, multiple themes, difficulty, and progress tracking.
- [ ] **Player accounts.** Add sign-in, saved games and studies, export and deletion, and tested backup restoration.
- [ ] **Live play.** Harden the existing invite and pairing prototypes with server-authoritative clocks, reconnects, resignation, draws, and durable results.
- [ ] **Rated competition.** Add ratings, time-control pools, matchmaking, moderation, and fair-play review before enabling rated games.
- [ ] **Learning and community.** Add shared studies, opening exploration, tournaments, and player profiles in order of observed demand.
- [ ] **Native app.** After the website is deployed and the core API is stable, reuse the Rust chess library and test the same positions on the first native target.

The immediate implementation task is milestone 1. The first public deployment is milestone 4. Multiplayer and account work can ship independently after the analysis website is live.
