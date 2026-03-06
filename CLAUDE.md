# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
cargo build          # build
cargo run            # run the GUI
cargo test           # run all tests
cargo test perft     # run perft (move generation correctness) tests
cargo test -- --nocapture  # run tests with stdout visible
```

## Architecture

This is a Rust chess engine with a macroquad GUI. Dependencies: `macroquad` (graphics) and `once_cell` (lazy statics).

### Board Representation

Bitboard layout: square index = `rank * 8 + file`, so A1=0, H1=7, A8=56, H8=63.

`Position` stores `bb: [[u64; 6]; 2]` — indexed by `[Color][Piece]`. Color::White=0, Color::Black=1. Piece indices: Pawn=0, Knight=1, Bishop=2, Rook=3, Queen=4, King=5. Derived occupancy bitboards (`white_occ`, `black_occ`, `occ`) are recomputed after every move via `update_occ()`.

### Move Encoding (`move_encoder.rs`)

`Move` is a packed `u32`:
- bits 0–5: from square
- bits 6–11: to square
- bits 12–15: promotion piece (`Promo` enum)
- bits 16–19: move flag (`MoveFlag` enum: Quiet, Capture, DoublePush, EnPassant, Castle, Promo, PromoCapture)

### Move Generation Pipeline

1. **`pseudo_moves.rs`** — `PSEUDO` (lazy static) holds pre-computed attack tables for non-sliding pieces (pawns, knights, king) and unobstructed rays for sliders.
2. **`magic_bitboards.rs`** — `rook_attacks_slow` / `bishop_attacks_slow` compute sliding piece attacks via ray-casting (no magic bitboards yet despite the module name).
3. **`check_state.rs`** — `CheckState::build()` computes per-move: checkers, checker count, `check_mask` (squares that block/resolve check), `unsafe_mask` (squares attacked by enemy, for king moves), pinned pieces, and per-square pin rays.
4. **`move_generator.rs`** — `generate(pos)` produces fully legal moves. In double check, only king moves are generated. Otherwise, moves are filtered by `check_mask` and `pin_rays` from `CheckState`.

### Position Make/Unmake

`Position::make_move` returns an `Undo` struct capturing all state needed to restore the position. `Position::unmake_move(undo)` fully restores without re-parsing FEN. Both call `update_occ()` and `update_check_state()` at the end.

### Testing

Correctness is validated via perft tests in `perft.rs`. These count leaf nodes to a given depth for known positions (startpos, kiwipete, positions 3–6 from the standard perft suite). `perft_divide` breaks counts per root move for debugging.

### Placeholders

`engine.rs` and `evaluation.rs` are empty — search and evaluation are not yet implemented.
