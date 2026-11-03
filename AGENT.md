# shinra-examples — agent instructions

Games for the Shinra Engine. **All game logic lives here.** The engine
provides general essential tools and nothing else.

## The one rule that matters

`shinra-engine/` is a **different git repository and is not yours to edit**.
Your worktree is this repo. If a ticket seems to need an engine change, that
is a planning decision, not something to work around:

> Stop. Set the ticket to `debugging`, and write in its doc exactly which
> engine primitive is missing and why.

Never add a component, stage, pass kind, key binding, physics constant,
sprite concept or dialogue concept to any `se-*` crate. The commit is
rejected automatically if the engine checkout is dirty.

## Layout — this is the whole configuration

**A `.rs` at depth 1 is a module. Anything deeper is a source file inside one.**

```
game1/
├── contract.wit                                   the spec — required
├── asset/   bunny.rs  quad.rs  teapot.rs  bunny/model.obj
├── game/    game1.rs
├── process/ orbit.rs  spin.rs  breathe.rs  math/mod.rs    shared: no sibling .rs
└── render/  solid.rs  ghost.rs
             solid/shader.wgsl                              private to solid.rs
             ghost/shader.wgsl                               private to ghost.rs
```

There is no `Cargo.toml` and no manifest — the tree is the configuration.
There is also no `bundle/` folder and no `se::layouts!`/`se::buffers!`/
`se::graph!`/`se::control!`/`se::assets!`/`se::stages!` macros: those were an
earlier generation of this engine and are gone from `se` — using one now
fails at `components!`'s `compile_error!`, which names the replacement. The
contract is `contract.wit`; the only macros a module writes against are
`#[se::stage]`, `#[se::pair]` and `se::asset!`. A game module (`game/*.rs`)
and a render module (`render/*.rs`) are plain `extern "C" fn tick`/`record` —
no macro, checked against the contract by the host at load time.

`game1/` is the worked reference. Read it before writing anything.

## Shaders are `.wgsl` files, never strings in `.rs`

WGSL lives in its own file inside the render module's private folder and is
pulled in as bytes, not a Rust string literal, and linked into a custom
section the host reads without instantiating anything:

```rust
// render/solid.rs
#[used]
#[link_section = "se.wgsl"]
static WGSL: [u8; include_bytes!("solid/shader.wgsl").len()] =
    *include_bytes!("solid/shader.wgsl");
```

One `shader.wgsl` per render module is the current convention. A folder named
after a sibling `.rs` is private to it (`render/solid/`); one without is
shared across the category (`process/math/`, reached as
`crate::process::math`).

## Build and check

```bash
export SHINRA_ENGINE=/abs/path/to/shinra-engine     # set in the hive .env
"$SHINRA_ENGINE/target/debug/shinra" build <game>
"$SHINRA_ENGINE/target/debug/shinra" shot  <game> -n 3 --size 100x56 > /tmp/x.ppm
```

`build` compiles every module that exists, even when the game is not complete
yet — so **your module is checkable the moment you write it**, before the
rest of its story lands. It prints what the game still needs and exits 0.
That note is expected while a game is being written; it is not a failure and
it is not something for you to fix by inventing the missing modules.

`shot` needs a complete game (at least a `render/` and a `game/` module). If
yours is not complete yet, `build` is the whole of your verification — say so
and stop. Never go reverse-engineering the engine's `rustc` invocation to work
around this; if `build` cannot check your file, that is a tooling gap to
report.

When the game is complete: exit 0, **zero** `Validation Error` lines on
stderr, and a frame that is not one flat colour. `SE_DUMP_WGSL=/tmp/wgsl`
writes each pass's generated shader when a pass misbehaves.

Do not run `cargo` in the engine repo. The `shinra` binary is already built.

## Things that will bite you

- A module loses its `static`s when it is hot-swapped. State that must survive
  is a **component or control var**.
- There is no separate `start` entry point. `tick` runs again after every
  reload exactly as on a normal frame, so reconciliation — compare what should
  exist against what does — happens inline in `tick`, idempotently, never as
  a blind spawn.
- A stage cannot spawn, cannot read assets, and cannot reach a row outside its
  signature. That is deliberate.
- Shader-visible fields must be `f32/i32/u32` and must not be WGSL reserved
  words (`target`, `filter`, `sampler`, …). The engine names the offender.
- Modules share nothing across categories, not even constants: a kind id used
  by both a `game/*.rs` and a `process/*.rs` is declared separately in each,
  on purpose — do not try to factor it into a shared crate.
- The engine's render replay is single-pass today. There is no sampled
  previous-frame buffer, so a feedback/trail effect is not currently
  expressible in a render module — that is a missing primitive, not something
  to fake by writing to the current frame's own target.
