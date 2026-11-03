//! No stage here, on purpose. Every card's `zone` and `pos` are written
//! directly by `game/game6.rs` on a discrete key edge (Space draws from
//! stock, Enter places onto a foundation) — there is no continuous
//! per-frame motion like game1's orbit or game4's fly for a stage to own, so
//! there is nothing to query over the pool every frame. This file exists
//! only to fill the process slot — `shot`/`run` refuse to load a game with
//! no `process/*.rs` at all — not to declare one. Same shape as game5's
//! `settle.rs`.
