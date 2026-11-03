//! No stage here, on purpose. Every tile's `pos` is written directly by
//! `game/game5.rs` on a discrete arrow-key edge (see contract.wit's header):
//! there is no continuous per-frame motion like game1's orbit or game4's fly
//! for a stage to own, so there is nothing to query over the pool every
//! frame. This file exists only to fill the process slot — `shot`/`run`
//! refuse to load a game with no `process/*.rs` at all — not to declare one.
