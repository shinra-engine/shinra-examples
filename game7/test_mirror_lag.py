#!/usr/bin/env python3
"""Asserts game7's mirror reflection is exactly one frame behind the real
body (task-282's acceptance matrix), by shelling out to `shinra shot` and
decoding its PPM output — the convention `verify-task.sh`/`verify.sh` already
use for "not one flat colour", extended here to a precise position check.

No existing per-game test harness exists in this repo (see this file's
sibling modules); this stands alone under game7/, as task-282's doc allows.

Physics is reproduced here, not read back from the engine: `game/game7.rs`
seeds `motion = {pos_x: 0, speed: 1.2, bound: 2.0}` and `process/bounce.rs`
adds `speed * STEP` every tick with no other state. `se-vm/src/clock.rs`
fixes `STEP = 1/60` and `shot.rs` probes `vm.frame(0)` once before its real
`start..end` loop — but `game/game7.rs`'s `tick` unconditionally re-seeds
`motion` whenever `clock.frame == 0`, so that probe's own bounce advance is
overwritten by the loop's own frame-0 call before anything is drawn. Net
result, confirmed against a real shot below: after `shinra shot game7 -n N`,
the drawn body sits at `pos(N-1) = N * speed * STEP`, and the mirror (reading
`TARGET_HISTORY`'s PREV, i.e. the previous loop iteration's write) shows
`pos(N-2) = (N-1) * speed * STEP` — one tick behind, independent of N.
"""
import os
import subprocess
import sys

HALF_W = 3.0  # render/mirror/shader.wgsl's HALF_W
BODY_HALF = 0.35  # render/mirror/shader.wgsl's BODY_HALF
SPEED = 1.2  # game/game7.rs's Motion.speed seed
STEP = 1.0 / 60.0  # se-vm/src/clock.rs's STEP

WIDTH, HEIGHT = 1200, 200
N_FRAMES = 4  # small: keeps pos_x far from `bound` so no bounce occurs


def world_x_at_col(col, width):
    p = (col + 0.5) / width
    return (p * 2.0 - 1.0) * HALF_W


def predicted_cols(pos_x, width):
    cols = [c for c in range(width) if abs(world_x_at_col(c, width) - pos_x) <= BODY_HALF]
    if not cols:
        return None
    return min(cols), max(cols)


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


def band_cols(pixels, width, row_lo, row_hi, bg):
    cols = set()
    for r in range(row_lo, row_hi):
        base = r * width * 3
        for c in range(width):
            if pixels[base + c * 3 : base + c * 3 + 3] != bg:
                cols.add(c)
    return (min(cols), max(cols)) if cols else None


def run_shot(shinra, repo_root, n):
    out = subprocess.run(
        [shinra, "shot", "game7", "-n", str(n), "--size", f"{WIDTH}x{HEIGHT}"],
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

    build = subprocess.run([shinra, "build", "game7"], cwd=repo_root, capture_output=True)
    if build.returncode != 0:
        sys.exit(f"FAIL: shinra build game7 exited {build.returncode}:\n{build.stderr.decode(errors='replace')}")

    frame_a = run_shot(shinra, repo_root, N_FRAMES)
    frame_b = run_shot(shinra, repo_root, N_FRAMES)
    if frame_a != frame_b:
        sys.exit("FAIL: two shots at the same -n produced different pixels (non-deterministic)")

    pixels = parse_ppm(frame_a, WIDTH, HEIGHT)
    bg = pixels[0:3]

    top = band_cols(pixels, WIDTH, 0, HEIGHT // 2, bg)
    bot = band_cols(pixels, WIDTH, HEIGHT // 2, HEIGHT, bg)
    if top is None or bot is None:
        sys.exit(f"FAIL: expected a body in both halves, got top={top} bottom={bot}")

    pos_real = N_FRAMES * SPEED * STEP
    pos_reflect = (N_FRAMES - 1) * SPEED * STEP
    pos_lag2 = (N_FRAMES - 2) * SPEED * STEP
    cols_real = predicted_cols(pos_real, WIDTH)
    cols_reflect = predicted_cols(pos_reflect, WIDTH)
    cols_lag2 = predicted_cols(pos_lag2, WIDTH)

    if top == cols_real:
        real, other = top, bot
    elif bot == cols_real:
        real, other = bot, top
    else:
        sys.exit(f"FAIL: neither band {top}/{bot} matches the predicted real-body columns {cols_real}")

    if other == cols_real:
        sys.exit(f"FAIL: reflection at {other} matches the current frame (0 lag), expected {cols_reflect}")
    if other == cols_lag2:
        sys.exit(f"FAIL: reflection at {other} matches a two-frame lag {cols_lag2}, expected {cols_reflect}")
    if other != cols_reflect:
        sys.exit(f"FAIL: reflection at {other} does not match the expected one-frame lag {cols_reflect}")

    print(f"PASS: real body at columns {real}, reflection one tick behind at {other}")


if __name__ == "__main__":
    main()
