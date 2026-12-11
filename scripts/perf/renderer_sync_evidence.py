"""Qualify a renderer-present probe from a scrolling G0 warmup on one display."""
import argparse
import bisect
import json
import math
from statistics import median
from pathlib import Path

# Fixed before capture. At 120 Hz this is less than one eighth of a refresh.
MAX_SEPARATION_MS = 1.0


def observer_gaps(refresh):
    """Return right endpoints of missing callback intervals on the 120 Hz fixture."""
    period = 1.0 / 120
    gaps = set()
    intervals = [right - left for left, right in zip(refresh, refresh[1:])]
    for i in range(3, len(intervals) - 3):
        if intervals[i] <= 1.5 * period:
            continue
        # Independent of the drawable stream. Both flanks must establish 120 Hz.
        flanks = (intervals[i - 3:i], intervals[i + 1:i + 4])
        if all(abs(median(flank) - period) <= MAX_SEPARATION_MS / 1000 for flank in flanks):
            gaps.add(i + 1)
    return gaps


def qualify(probe, log, display_id):
    rows = [line.split() for line in probe.read_text().splitlines()]
    header, = [r[1:] for r in rows if r[0] == "display"]
    screen, screens, refresh_count, frame_count = map(int, header)
    timebase, = [r[1:] for r in rows if r[0] == "timebase"]
    numer, denom = map(int, timebase)
    boundaries = [list(map(int, r[1:])) for r in rows if r[0] == "boundary"]
    begin, end = (b[0] for b in boundaries)
    if not 0 < begin < end or min(numer, denom) <= 0:
        raise ValueError("invalid measurement clock")
    events = [json.loads(line.removeprefix("RUSTUI_G0_LOG ")) for line in log.read_text().splitlines()
              if line.startswith("RUSTUI_G0_LOG ")]
    start, = [e for e in events if e["event"] == "start"]
    stop, = [e for e in events if e["event"] == "end"]
    if not stop["valid"] or start["scene"] != stop["scene"] or (start["width"], start["height"], start["scale"]) != (1200, 800, 2):
        raise ValueError("invalid scene or unexpected viewport")
    if screens != 1 or screen != display_id:
        raise ValueError(f"unexpected display {screen} ({screens} online)")
    refresh = [float(r[1]) for r in rows if r[0] == "refresh"]
    frames = [r for r in rows if r[0] == "frame"]
    if not refresh or len(refresh) != refresh_count or len(frames) != frame_count:
        raise ValueError("incomplete observer output")
    if not all(math.isfinite(t) and t > 0 for t in refresh) or any(b <= a for a, b in zip(refresh, refresh[1:])):
        raise ValueError("invalid display-frame timestamps")
    for row in frames:
        if len(row) != 10 or any(row[col] not in ("0", "1") for col in (3, 4, 5, 7)):
            raise ValueError("malformed drawable record")
        if not math.isfinite(float(row[6])) or float(row[6]) < 0:
            raise ValueError("invalid on-screen presentation timestamp")
    disabled = any(r[3] == "0" or (r[5] == "1" and r[4] == "0") for r in frames)
    frames = [r for r in frames if begin <= int(r[1]) < end]
    shown = [float(row[6]) for row in frames if row[5] == "1" and float(row[6]) > 0]
    sync = sum(r[3] == "1" and r[4] == "1" for r in frames)
    missed = sum(r[5] != "1" for r in frames)
    gaps = observer_gaps(refresh)
    unobserved = 0
    offsets = []
    for stamp in shown:
        i = bisect.bisect_left(refresh, stamp)
        offset = 1000 * min(abs(t - stamp) for t in refresh[max(0, i - 1):i + 1])
        offsets.append(offset)
        if offset > MAX_SEPARATION_MS and i in gaps:
            # An off-phase presentation inside a gap is still a violation.
            elapsed = stamp - refresh[i - 1]
            slot = round(elapsed * 120)
            if slot >= 1 and abs(elapsed - slot / 120) * 1000 <= MAX_SEPARATION_MS:
                unobserved += 1
    scale = numer / denom * 1e-9
    observed_window = refresh[0] <= begin * scale and refresh[-1] >= end * scale
    present_window = bool(shown) and min(shown) >= refresh[0] and max(shown) <= refresh[-1]
    matched = sum(offset <= MAX_SEPARATION_MS for offset in offsets)
    broken = []
    if not frames or len(set(shown)) < 2:
        broken.append("insufficient distinct on-screen presentations")
    if disabled or sync != len(frames) or missed:
        broken.append("missing callback or live layer sync not continuously enabled")
    if not observed_window or not present_window:
        broken.append("display timestamps do not bracket the full block and its presentations")
    if unobserved * 200 > len(shown):
        broken.append("over 0.5% of shown frames fall in observer gaps")
    if matched + unobserved != len(shown):
        broken.append("on-screen presentations outside the display-frame tolerance")
    return dict(scene=start["scene"], display_id=screen, submitted=len(frames), delivered=len(frames)-missed,
                sync_at_both_edges=sync, shown=len(shown), skipped=len(frames)-missed-len(shown),
                refresh_callbacks=refresh_count, matched=matched, unobserved=unobserved,
                observed_violations=len(shown) - matched - unobserved, max_separation_ms=max(offsets, default=None),
                bracketed=observed_window and present_window, reasons=broken, proven=not broken)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("probe", type=Path)
    parser.add_argument("app_log", type=Path)
    parser.add_argument("display_id", type=int)
    args = parser.parse_args()
    result = qualify(args.probe, args.app_log, args.display_id)
    print(json.dumps(result, indent=2))
    raise SystemExit(0 if result["proven"] else 1)
