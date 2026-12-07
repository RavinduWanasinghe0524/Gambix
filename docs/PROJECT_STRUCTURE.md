# Gambix project structure

```text
Gambix/
├── Cargo.toml             Rust package and dependencies
├── Cargo.lock             Resolved Rust dependency versions
├── src/
│   ├── lib.rs             Reusable tactical analysis library
│   ├── analysis.rs        Position snapshots and PGN replay
│   ├── main.rs            Web server entry point and current HTTP handlers
│   └── server/
│       ├── mod.rs         Server module declarations
│       └── rooms.rs       Multiplayer room routes and in-memory state
├── web/
│   └── board.html         Current analysis board prototype
├── assets/                Logo and other brand artwork
├── tests/
│   ├── tactics.rs         Rust tactical tests
│   └── symbolic/          Python reference detector tests
├── gambix/                Python reference implementation
├── scripts/ci/            CI verification scripts
├── .github/workflows/     Rust and Python checks
├── DESIGN.md              Visual and interaction decisions
└── WEBSITE_TASKS.md       Web release milestones and acceptance checks
```

## Where the next features belong

| Area | Location | Responsibility |
|---|---|---|
| Chess library | `src/lib.rs` and modules it exports | Position analysis and evidence reusable by the later native app |
| Rust web interface | `src/server/` and `web/` | Server-rendered board interactions, templates, styles, and static assets |
| Stockfish integration | `src/server/` | Engine process, time limits, and request handling |
| Rust and Python parity | `scripts/ci/check_rust_parity.py` | Compare the analysis endpoint with Python on deterministic positions |
| Release packaging | Repository root and `.github/workflows/` | Container build and deployment workflow |

The scaffold keeps one Cargo package. Add modules as each feature is implemented. Native app packaging comes after the web release, with the chess library shared between both targets.
