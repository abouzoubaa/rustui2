# Editor first-paint cost

[Source-row profiles and reuse misses](source/README.md) · [Gutter digit and pair probes](gutter/README.md) · [Isolated release comparisons and P3b](MEASUREMENTS.md)

## Pixel, text and caret checks

The reference is the pre-ticket build at `09cfef33f8dc45932660ff689c7cf422cba514af`. Each build runs the same three native Lab fixtures. Six surfaces cover the first edited and settled frames for middle Enter, block close and string close. Two cover Arabic and Japanese IME preedit with a verified ligature, proportional digits, tabs, wrapping and bidi text. Three cover reversed selection before scrolling, after scrolling away, and after returning. The test checks selection direction, text and caret position as well as the full surface. The scratch fixture gives the scrollbar the same animation time at each prepaint and enables the full-shape verifier.

Run from a clean checkout of the revision being compared on the same macOS host, with Pillow installed. Each command writes eleven 2400 × 1600 PNGs and the SHA-256 of each decoded RGBA surface. The fixture rejects a missing capture or differing clock implementation.

```sh
python3 docs/stage-r/latest/editor-1e/verify-frames.py /tmp/rustui-editor-candidate \
  --reference docs/stage-r/latest/editor-1e/pre-ticket-frames.json
```

[Pre-ticket surface hashes](pre-ticket-frames.json) · [Source-change results](source-frames.json) · [Gutter-change results, 11/11 exact](gutter-frames.json) · [L-0202 light and dark comparisons against v0.6.0](../editor-1d/README.md)

## Release benchmark

Use the pinned toolchain and each revision's own lockfile. Build the original headless benchmark with `cargo bench --no-run -p rustui-lab --bench headless --features headless-bench --locked --offline`. Run `scripts/check.sh --perf` with the original benchmark and limits. For the isolated comparisons, each arm uses the same three-case selector shown in the build identity. It runs before any workload timer. Warm typing uses the original warm-typing entry point. Each comparison records the SHA-256 of the executable actually invoked.

The measured commands are `headless typing-newline 100`, `headless typing-edit-matrix 100`, and `headless typing-warm 2000`. Each arm gets an unscored warmup, followed by two identical-binary runs. A/A must qualify for the same timer on both arms before scoring. The qualified comparisons use five matched blocks with alternating execution order. The raw JSON records the invocation order of each block and both CPU and wall p10 readings. A failed A/A is recorded as PENDING.


The pre-ticket executable for the first comparison was frozen at `ea8d92966b543b745955dd4dba1cbed26c158cee`. Comparing that commit with `09cfef33` found only a test-only first-paint fixture change under `crates/` and `apps/`, with the manifests and lockfile identical. The second comparison uses the exact source-change binary from the first comparison. Each original P3b invocation separately identifies its unfiltered binary. Cargo emitted an optional debug-section tool warning from `rust-objcopy` on the pinned toolchain and produced the release executable successfully.
