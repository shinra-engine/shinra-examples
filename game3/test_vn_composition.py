#!/usr/bin/env python3
"""Asserts game3's frame composites its three sprite kinds (task-297's
acceptance matrix) in the right screen regions, by shelling out to
`shinra shot` and decoding its PPM output — the convention
`game7/test_mirror_lag.py` already uses, extended here to a layered-scene
layout check instead of a single moving body.

No shared per-game test harness exists in this repo (see this file's sibling
module); this stands alone under game3/, as game7/test_mirror_lag.py already
does for its own game.

Positions are reproduced here from the source that writes them, not read back
from the engine:
- `game/game3.rs` sets `view = {half_w: 1.6, half_h: 0.9, cx: 0, cy: 0}` every
  tick and never moves it.
- `game/game3/cast.rs` writes one `Sprite{kind: 0}` per actor, `pos.x =
  (t*2-1)*1.6*0.62` with `t=(k+0.5)/cast`, `pos.y = 0.05`, `size = (0.34,
  0.52)`. Act 1 (`asset/act1/story.rpy`) names 3 actors (jessie, barret,
  cloud — confirmed by `game/game3/parse.rs`'s own
  `act1_has_three_actors` test), and is the default act (`Stage.act` starts
  at 0, and asset ids are assigned in sorted file-name order by
  `se-cli/src/live.rs::load_assets`, so `act1/story.rpy` is blob slot 0).
- `game/game3/glyph.rs` writes one `Sprite{kind: 1}` box row at
  `PANEL_CENTER_Y = -0.9*0.62`, sized `(2*1.6*0.9, 2*0.9*0.26)`, then one
  `Sprite{kind: 2}` glyph row per revealed character of the current line, in
  a 43x3 grid inset from the panel.
- The box and actor quads never overlap (box top is well below the actors'
  lowest extent), so no painter's-order ambiguity exists to assert on here —
  this test instead checks each kind draws into its own, separate region and
  that nothing else draws over the plain clear-colour backdrop.
- No `kind == 3` (backdrop) branch exists in `render/vn/shader.wgsl` today
  (it falls through to `discard`); the flat clear colour set by
  `render/vn.rs`'s `BEGIN_PASS` command is the only "backdrop" this test can
  assert on, and it is what the acceptance matrix's "backdrop visible where
  nothing else draws" reduces to while that kind is unimplemented.

Reader timing (`game/game3/reader.rs`): `tick(frame)` restarts the cursor
whenever its own `frame` argument is 0, and `se-cli/src/shot.rs` probes
`vm.frame(0)` once before its real `0..N` loop — the loop's own `frame=0`
call re-restarts the cursor, discarding the probe's effect (the same
overwrite `test_mirror_lag.py` documents for game7's physics). So after
`shinra shot game3 -n N`, `step()` has run for frames `1..N-1`, each adding
`dt = 1/60` to `elapsed`, giving `revealed = floor((N-1)/60 * 32)` glyphs of
line 0 ("Mako pressure is climbing. Someone left the bleed valve shut.",
spoken by jessie, slot 0 — the first `say` in `asset/act1/story.rpy`).
"""
import os
import subprocess
import sys

VIEW_HALF_W = 1.6  # game/game3.rs tick(): view.half_w
VIEW_HALF_H = 0.9  # game/game3.rs tick(): view.half_h

CAST = 3  # act1's actor count (parse.rs::act1_has_three_actors)
ACTOR_Y = 0.05  # game/game3/cast.rs: s.pos[1]
ACTOR_SIZE = (0.34, 0.52)  # game/game3/cast.rs: s.size

BOX_BOTTOM = 0.62  # game/game3/glyph.rs: BOX_BOTTOM
BOX_HALF_W_FRAC = 0.90  # game/game3/glyph.rs: BOX_HALF_W
BOX_HALF_H_FRAC = 0.26  # game/game3/glyph.rs: BOX_HALF_H
PANEL_HALF_W = VIEW_HALF_W * BOX_HALF_W_FRAC
PANEL_HALF_H = VIEW_HALF_H * BOX_HALF_H_FRAC
PANEL_CENTER_Y = -VIEW_HALF_H * BOX_BOTTOM

PLATE_HALF_H_FRAC = 0.052  # game/game3/glyph.rs: PLATE_HALF_H
PLATE_GAP = 0.018  # game/game3/glyph.rs: PLATE_GAP
MARGIN_X = 0.08  # game/game3/glyph.rs: MARGIN_X
MARGIN_BOTTOM = 0.04  # game/game3/glyph.rs: MARGIN_BOTTOM
COLS = 43  # game/game3/glyph.rs: COLS
ROWS = 3  # game/game3/glyph.rs: ROWS

TEXT_HALF_W = PANEL_HALF_W - MARGIN_X
TEXT_LEFT = -TEXT_HALF_W
TEXT_TOP = PANEL_CENTER_Y + PANEL_HALF_H - VIEW_HALF_H * PLATE_HALF_H_FRAC - PLATE_GAP
TEXT_BOTTOM = PANEL_CENTER_Y - PANEL_HALF_H + MARGIN_BOTTOM
CELL_W = (TEXT_HALF_W * 2.0) / COLS
CELL_H = (TEXT_TOP - TEXT_BOTTOM) / ROWS

CPS = 32.0  # game/game3/reader.rs: CPS
STEP = 1.0 / 60.0  # se-vm/src/clock.rs: STEP
LINE0_TEXT = "Mako pressure is climbing. Someone left the bleed valve shut."  # asset/act1/story.rpy, jessie's first line

N_FRAMES = 30  # revealed = floor((N_FRAMES-1)*STEP*CPS); kept well short of LINE0_TEXT's length

SCALE = 200.0  # px per world unit
WIDTH, HEIGHT = int(VIEW_HALF_W * 2 * SCALE), int(VIEW_HALF_H * 2 * SCALE)  # 640x360, same aspect as `view`

BLOCK_RADIUS = 4


def world_to_px(x, y):
    col = int(round((x + VIEW_HALF_W) / (2.0 * VIEW_HALF_W) * WIDTH))
    row = int(round((VIEW_HALF_H - y) / (2.0 * VIEW_HALF_H) * HEIGHT))
    return col, row


def actor_center(k):
    t = (k + 0.5) / CAST
    x = (t * 2.0 - 1.0) * VIEW_HALF_W * 0.62
    return world_to_px(x, ACTOR_Y)


def box_center():
    return world_to_px(0.0, PANEL_CENTER_Y)


def glyph_cell_center(col):
    x = TEXT_LEFT + CELL_W * (col + 0.5)
    y = TEXT_TOP - CELL_H * 0.5  # row 0
    return world_to_px(x, y)


def parse_ppm(data, width, height):
    assert data[:2] == b"P6", "not a P6 PPM"
    nl, i = 0, 0
    while nl < 3 and i < len(data):
        if data[i : i + 1] == b"\n":
            nl += 1
        i += 1
    header = data[:i]
    assert header == f"P6\n{width} {height}\n255\n".encode(), f"unexpected PPM header {header!r}"
    pixels = data[i : i + width * height * 3]
    assert len(pixels) == width * height * 3, "truncated pixel data"
    return pixels


def block_mean(pixels, width, height, col, row, radius=BLOCK_RADIUS):
    lo_c, hi_c = max(0, col - radius), min(width - 1, col + radius)
    lo_r, hi_r = max(0, row - radius), min(height - 1, row + radius)
    sums = [0, 0, 0]
    n = 0
    for r in range(lo_r, hi_r + 1):
        base = r * width * 3
        for c in range(lo_c, hi_c + 1):
            off = base + c * 3
            sums[0] += pixels[off]
            sums[1] += pixels[off + 1]
            sums[2] += pixels[off + 2]
            n += 1
    return tuple(s / n for s in sums)


def chan_diff(a, b):
    return sum(abs(x - y) for x, y in zip(a, b))


def run_shot(shinra, repo_root, n):
    out = subprocess.run(
        [shinra, "shot", "game3", "-n", str(n), "--size", f"{WIDTH}x{HEIGHT}"],
        cwd=repo_root,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=False,
    )
    if out.returncode != 0:
        sys.exit(f"FAIL: shinra shot exited {out.returncode}:\n{out.stderr.decode(errors='replace')}")
    err = out.stderr.decode(errors="replace")
    if "Validation Error" in err:
        sys.exit(f"FAIL: Validation Error in shot stderr:\n{err}")
    return out.stdout


def main():
    engine = os.environ.get("SHINRA_ENGINE")
    if not engine:
        sys.exit("FAIL: SHINRA_ENGINE is not set")
    shinra = os.path.join(engine, "target", "debug", "shinra")
    if not os.path.isfile(shinra):
        sys.exit(f"FAIL: {shinra} not found or not built")
    repo_root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

    build = subprocess.run([shinra, "build", "game3"], cwd=repo_root, capture_output=True)
    if build.returncode != 0:
        sys.exit(f"FAIL: shinra build game3 exited {build.returncode}:\n{build.stderr.decode(errors='replace')}")

    frame_a = run_shot(shinra, repo_root, N_FRAMES)
    frame_b = run_shot(shinra, repo_root, N_FRAMES)
    if frame_a != frame_b:
        sys.exit("FAIL: two shots at the same -n produced different pixels (non-deterministic)")

    pixels = parse_ppm(frame_a, WIDTH, HEIGHT)

    revealed = int((N_FRAMES - 1) * STEP * CPS)
    if revealed < 1 or revealed >= len(LINE0_TEXT):
        sys.exit(f"FAIL: test's own N_FRAMES={N_FRAMES} gives revealed={revealed}, outside the intended 1..{len(LINE0_TEXT)-1} range")
    unrevealed_col = revealed + 5
    if unrevealed_col >= COLS:
        sys.exit(f"FAIL: test's own revealed={revealed} leaves no safe unrevealed column before COLS={COLS}")

    # Backdrop: a point above both the actors' and the box's quads, so
    # nothing else can draw there — whatever colour this is IS the backdrop
    # in the current (kind==3-less) implementation.
    bg_col, bg_row = world_to_px(0.0, 0.75)
    bg = block_mean(pixels, WIDTH, HEIGHT, bg_col, bg_row)

    # Actors: one silhouette per cast member, each distinct from the backdrop.
    for k in range(CAST):
        c, r = actor_center(k)
        mean = block_mean(pixels, WIDTH, HEIGHT, c, r)
        if chan_diff(mean, bg) <= 20:
            sys.exit(f"FAIL: actor {k} at px({c},{r}) does not stand out from backdrop {bg}: got {mean}")

    # Dialogue box: distinct from the backdrop, and in the lower portion of
    # the frame (its own quad's world y is well below the actors' and below
    # view-centre).
    box_c, box_r = box_center()
    box_mean = block_mean(pixels, WIDTH, HEIGHT, box_c, box_r)
    if chan_diff(box_mean, bg) <= 20:
        sys.exit(f"FAIL: dialogue box at px({box_c},{box_r}) does not stand out from backdrop {bg}: got {box_mean}")
    if box_r <= HEIGHT // 2:
        sys.exit(f"FAIL: dialogue box centre row {box_r} is not in the lower half of the frame (height {HEIGHT})")
    actor_mid_row = actor_center(0)[1]
    if box_r <= actor_mid_row:
        sys.exit(f"FAIL: dialogue box row {box_r} is not below the actors' row {actor_mid_row}")

    # Glyphs: the revealed character's cell differs from an as-yet-unrevealed
    # cell in the same row (both sit over the same box plate otherwise).
    gc, gr = glyph_cell_center(0)
    glyph_mean = block_mean(pixels, WIDTH, HEIGHT, gc, gr)
    uc, ur = glyph_cell_center(unrevealed_col)
    plate_mean = block_mean(pixels, WIDTH, HEIGHT, uc, ur)
    if chan_diff(glyph_mean, plate_mean) <= 10:
        sys.exit(
            f"FAIL: revealed glyph cell at px({gc},{gr}) does not stand out from the "
            f"unrevealed cell at px({uc},{ur}) (plate {plate_mean}): got {glyph_mean}"
        )

    print(
        f"PASS: backdrop {bg}, actors distinct, box at row {box_r} (> {HEIGHT // 2}), "
        f"glyph cell {glyph_mean} vs plate {plate_mean}"
    )


if __name__ == "__main__":
    main()
