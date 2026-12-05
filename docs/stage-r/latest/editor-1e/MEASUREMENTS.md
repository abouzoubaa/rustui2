# Isolated release measurements

CPU is process CPU per key. Wall is per-key p10. Each scored cell reports the median across five alternating matched pairs. An identical-binary A/A difference beyond ±3% excludes that timer. Both warm typing timers must qualify together. The original P3b command uses its own unmodified workload set, controls and absolute limits.

## Source change

Commit `d857ac633393c88b45bfdf3ff10bb6f16e6f9492`, parent `09cfef33f8dc45932660ff689c7cf422cba514af`. The reference release is v0.6.0 at `b9a7a5040188eb7ff44677c3e7476fdb8022e594`.

| Timer | Against v0.6.0, CPU / wall | Against preceding commit, CPU / wall |
| --- | --- | --- |
| newline-middle.immediate | PENDING (A/A tag newline-middle.immediate cpu_ms -4.27%) | PENDING (A/A previous newline-middle.immediate cpu_ms -6.10%) |
| newline-middle.total | GAIN (-7.92% / -8.00%) | NEUTRAL (-0.14% / -0.26%) |
| block-close.immediate | INCONCLUSIVE (+3.27% / +2.44%) | INCONCLUSIVE (-0.80% / +0.68%) |
| block-close.total | NEUTRAL (+2.14% / +1.25%) | NEUTRAL (+0.92% / -0.21%) |
| string-close.immediate | PENDING (A/A candidate string-close.immediate cpu_ms -3.34%) | PENDING (A/A candidate string-close.immediate cpu_ms -3.34%) |
| string-close.total | NEUTRAL (-0.02% / -0.05%) | NEUTRAL (-0.36% / -0.58%) |
| typing.immediate | GAIN (-8.10% / -6.34%) | INCONCLUSIVE (-2.01% / -0.65%) |
| typing.total | INCONCLUSIVE (-3.00% / -1.66%) | NEUTRAL (-0.57% / -0.07%) |

[Each raw arm, A/A control and paired reading](source-pairs.json) · [Build identity](source-identity.json)

<details><summary>Identical-binary controls and individual pairs</summary>

CPU / wall p10 changes in percent. Each previous arm is the immediate parent of that change.

| Row | Tag A/A | Previous A/A | Candidate A/A |
| --- | ---: | ---: | ---: |
| newline-middle.immediate | -4.27 / +0.29 | -6.10 / -1.32 | -1.24 / -0.70 |
| newline-middle.total | -1.72 / -0.29 | -1.85 / -0.91 | -0.79 / -0.62 |
| block-close.immediate | -0.12 / +1.03 | +0.43 / -1.96 | -1.57 / -0.64 |
| block-close.total | -0.53 / -0.55 | +0.21 / +0.44 | -0.12 / +1.29 |
| string-close.immediate | +0.90 / -2.35 | -1.44 / -1.21 | -3.34 / -0.18 |
| string-close.total | +0.27 / +1.01 | -0.21 / -0.64 | -1.94 / -0.07 |
| typing.immediate | -0.75 / -0.40 | +1.38 / +0.45 | -0.29 / -0.12 |
| typing.total | -0.23 / -0.80 | +0.61 / +0.64 | +0.07 / +0.03 |

| Row | Reference | Verdict | Pair 1 | Pair 2 | Pair 3 | Pair 4 | Pair 5 |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| newline-middle.immediate | tag | PENDING (A/A) | — | — | — | — | — |
| newline-middle.total | tag | GAIN | -7.92 / -8.30 | -8.52 / -7.53 | -7.61 / -8.17 | -8.89 / -7.65 | -7.68 / -8.00 |
| newline-middle.immediate | previous | PENDING (A/A) | — | — | — | — | — |
| newline-middle.total | previous | NEUTRAL | -0.80 / -0.42 | +1.61 / +1.01 | -0.14 / -0.01 | +1.09 / -0.29 | -1.86 / -0.26 |
| block-close.immediate | tag | INCONCLUSIVE | +3.27 / +4.30 | +0.50 / +1.98 | +2.42 / +2.44 | +8.19 / +5.02 | +3.51 / -0.08 |
| block-close.total | tag | NEUTRAL | +2.26 / +1.25 | +1.46 / +1.23 | +1.31 / +1.00 | +2.14 / +2.67 | +2.14 / +2.93 |
| string-close.immediate | tag | PENDING (A/A) | — | — | — | — | — |
| string-close.total | tag | NEUTRAL | -0.37 / -1.53 | +0.61 / -0.04 | -0.21 / +0.50 | +0.14 / -0.88 | -0.02 / -0.05 |
| block-close.immediate | previous | INCONCLUSIVE | -0.80 / +0.68 | -2.10 / -0.49 | -0.90 / +0.85 | +6.35 / +2.87 | -0.17 / -1.48 |
| block-close.total | previous | NEUTRAL | +0.92 / -0.21 | -0.48 / -1.21 | -0.23 / -2.31 | +1.13 / +1.69 | +1.47 / +2.00 |
| string-close.immediate | previous | PENDING (A/A) | — | — | — | — | — |
| string-close.total | previous | NEUTRAL | -0.80 / -1.94 | +0.73 / -0.58 | -0.36 / +0.09 | +0.86 / +0.90 | -0.62 / -1.07 |
| typing.immediate | tag | GAIN | -4.32 / -6.28 | -8.10 / -6.34 | -8.40 / -6.54 | -8.71 / -6.83 | -4.14 / -5.17 |
| typing.total | tag | INCONCLUSIVE | -1.00 / -1.66 | -3.00 / -1.29 | -3.49 / -2.18 | -3.71 / -2.50 | -0.89 / -1.29 |
| typing.immediate | previous | INCONCLUSIVE | -2.64 / -0.65 | -3.29 / -1.17 | -0.74 / -0.78 | -2.01 / -0.47 | +0.11 / +0.47 |
| typing.total | previous | NEUTRAL | -0.57 / -0.22 | -1.79 / -0.59 | -0.52 / -0.07 | -1.39 / -0.07 | -0.40 / +0.00 |

| Qualified timer | Reference | Reference → candidate CPU ms/key |
| --- | --- | ---: |
| newline-middle.total | tag | 4.0620 → 3.7527 |
| newline-middle.total | previous | 3.7405 → 3.7527 |
| block-close.immediate | tag | 0.8178 → 0.8431 |
| block-close.total | tag | 14.8934 → 15.1900 |
| string-close.total | tag | 12.0226 → 12.0065 |
| block-close.immediate | previous | 0.8445 → 0.8431 |
| block-close.total | previous | 15.1248 → 15.1900 |
| string-close.total | previous | 12.0406 → 12.0065 |
| typing.immediate | tag | 0.3591 → 0.3320 |
| typing.total | tag | 1.6658 → 1.6169 |
| typing.immediate | previous | 0.3376 → 0.3320 |
| typing.total | previous | 1.6321 → 1.6169 |

</details>

The original P3b gate passed 10 of 14 rows. Its process exit was 1.

| P3b row | CPU ms | CPU limit | Wall p10 ms | Wall limit | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| typing.immediate | 0.3366 | 0.3731 | 0.2762 | 0.3029 | PASS |
| typing.total | 1.6500 | 1.7398 | 1.0672 | 1.1138 | PASS |
| newline-start.immediate | 0.6968 | 0.7858 | 0.6412 | 0.7039 | PASS |
| newline-start.total | 2.4613 | 3.1643 | 2.2944 | 2.9774 | PASS |
| newline-middle.immediate | 0.8957 | 0.8505 | 0.7998 | 0.7719 | REGRESSION |
| newline-middle.total | 3.7798 | 4.1764 | 3.4317 | 3.8800 | PASS |
| newline-end.immediate | 0.7703 | 0.7910 | 0.6831 | 0.7202 | PASS |
| newline-end.total | 3.3394 | 3.3901 | 3.0804 | 3.1817 | PASS |
| block-close.immediate | 0.8395 | 0.8609 | 0.7619 | 0.7646 | PASS |
| block-close.total | 15.2747 | 15.1841 | 14.7050 | 14.6996 | REGRESSION |
| string-close.immediate | 0.8774 | 0.8524 | 0.7953 | 0.7778 | REGRESSION |
| string-close.total | 12.0968 | 12.6545 | 11.5623 | 11.9293 | PASS |
| scroll | 0.1478 | 0.1490 | 0.1319 | 0.1343 | PASS |
| log | 0.5989 | 0.5880 | 0.5437 | 0.5398 | REGRESSION |

[P3b qualification and absolute readings](source-p3b.json)

## Gutter change

Commit `69adc672b37c6dc92c085c86ee72dffe90e52a8a`, parent `d857ac633393c88b45bfdf3ff10bb6f16e6f9492`. The reference release is v0.6.0 at `b9a7a5040188eb7ff44677c3e7476fdb8022e594`.

| Timer | Against v0.6.0, CPU / wall | Against preceding commit, CPU / wall |
| --- | --- | --- |
| newline-middle.immediate | REGRESSION (+8.19% / +7.72%) | NEUTRAL (+0.31% / +0.17%) |
| newline-middle.total | GAIN (-7.09% / -8.03%) | NEUTRAL (+0.34% / +0.75%) |
| block-close.immediate | INCONCLUSIVE (+3.18% / +1.86%) | INCONCLUSIVE (+0.37% / -0.73%) |
| block-close.total | NEUTRAL (+1.74% / +1.33%) | NEUTRAL (+0.15% / -0.74%) |
| string-close.immediate | REGRESSION (+3.35% / +3.91%) | NEUTRAL (+0.66% / +0.24%) |
| string-close.total | NEUTRAL (-0.03% / +0.48%) | NEUTRAL (+0.36% / +0.53%) |
| typing.immediate | GAIN (-6.38% / -6.74%) | NEUTRAL (+0.48% / -0.45%) |
| typing.total | INCONCLUSIVE (-1.85% / -2.01%) | NEUTRAL (+0.46% / -0.28%) |

[Each raw arm, A/A control and paired reading](gutter-pairs.json) · [Build identity](gutter-identity.json)

<details><summary>Identical-binary controls and individual pairs</summary>

CPU / wall p10 changes in percent. Each previous arm is the immediate parent of that change.

| Row | Tag A/A | Previous A/A | Candidate A/A |
| --- | ---: | ---: | ---: |
| newline-middle.immediate | -0.97 / +0.32 | +1.36 / +0.19 | +0.39 / -1.00 |
| newline-middle.total | -1.41 / -0.68 | +0.17 / -0.19 | +0.17 / -0.77 |
| block-close.immediate | +0.26 / -0.04 | -0.92 / +0.56 | -0.36 / -1.46 |
| block-close.total | +0.92 / +0.49 | -0.15 / -0.71 | +1.53 / +1.42 |
| string-close.immediate | -1.11 / -0.38 | +0.85 / -0.18 | +1.37 / +0.55 |
| string-close.total | -0.33 / -0.60 | +0.57 / +1.47 | +0.19 / -0.03 |
| typing.immediate | +1.40 / -0.09 | -1.93 / -0.39 | +1.34 / +0.55 |
| typing.total | +1.08 / +0.39 | -0.28 / -0.15 | -0.12 / +0.70 |

| Row | Reference | Verdict | Pair 1 | Pair 2 | Pair 3 | Pair 4 | Pair 5 |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |
| newline-middle.immediate | tag | REGRESSION | +7.05 / +7.46 | +7.66 / +7.72 | +8.19 / +9.32 | +8.36 / +7.46 | +11.78 / +8.18 |
| newline-middle.total | tag | GAIN | -7.44 / -8.33 | -6.96 / -6.46 | -7.09 / -7.51 | -8.30 / -8.03 | -6.92 / -8.20 |
| newline-middle.immediate | previous | NEUTRAL | -1.27 / -0.47 | +1.20 / -0.52 | +0.31 / +0.43 | +0.14 / +0.17 | +1.63 / +0.25 |
| newline-middle.total | previous | NEUTRAL | +0.09 / -0.13 | +1.33 / +0.91 | +0.34 / +1.49 | +0.75 / +0.75 | +0.30 / -0.78 |
| block-close.immediate | tag | INCONCLUSIVE | +3.18 / +2.05 | +1.75 / +1.37 | +4.52 / +1.52 | +2.74 / +1.86 | +5.79 / +2.33 |
| block-close.total | tag | NEUTRAL | +2.29 / +1.67 | +1.74 / +2.43 | +2.34 / +1.33 | +1.30 / +1.31 | +1.46 / +0.98 |
| string-close.immediate | tag | REGRESSION | +4.26 / +4.73 | +3.35 / +3.84 | +1.90 / +3.91 | +4.30 / +4.02 | +0.84 / +3.19 |
| string-close.total | tag | NEUTRAL | +0.55 / +1.54 | +0.33 / +0.48 | -0.23 / -1.44 | -0.30 / +0.23 | -0.03 / +0.60 |
| block-close.immediate | previous | INCONCLUSIVE | +0.77 / -0.01 | -1.17 / -0.47 | +0.37 / -0.73 | +2.23 / -1.02 | -3.47 / -1.69 |
| block-close.total | previous | NEUTRAL | +0.27 / -1.00 | +0.09 / -0.74 | +1.38 / +0.88 | +0.15 / -0.75 | -0.52 / -0.72 |
| string-close.immediate | previous | NEUTRAL | -0.21 / +0.82 | +0.66 / +0.24 | +0.66 / +1.81 | +0.80 / -0.39 | -1.10 / -1.12 |
| string-close.total | previous | NEUTRAL | +0.36 / +0.86 | -0.10 / +0.53 | +0.97 / +0.33 | +0.44 / +0.96 | -0.30 / -0.43 |
| typing.immediate | tag | GAIN | -6.38 / -6.09 | -5.93 / -6.74 | -3.80 / -6.28 | -7.50 / -7.32 | -7.13 / -7.23 |
| typing.total | tag | INCONCLUSIVE | -2.13 / -1.78 | -1.85 / -2.01 | -0.46 / -1.79 | -2.33 / -3.29 | -1.54 / -2.33 |
| typing.immediate | previous | NEUTRAL | -1.64 / -0.62 | +1.05 / -0.45 | +1.72 / +0.17 | +0.48 / -0.21 | -1.84 / -0.62 |
| typing.total | previous | NEUTRAL | -0.82 / -0.44 | +0.46 / -0.33 | +0.78 / -0.28 | +0.70 / -0.16 | -0.32 / +0.10 |

| Qualified timer | Reference | Reference → candidate CPU ms/key |
| --- | --- | ---: |
| newline-middle.immediate | tag | 0.8093 → 0.8715 |
| newline-middle.total | tag | 4.0161 → 3.7334 |
| newline-middle.immediate | previous | 0.8742 → 0.8715 |
| newline-middle.total | previous | 3.7165 → 3.7334 |
| block-close.immediate | tag | 0.8185 → 0.8545 |
| block-close.total | tag | 14.9562 → 15.2545 |
| string-close.immediate | tag | 0.8525 → 0.8759 |
| string-close.total | tag | 12.0708 → 12.1250 |
| block-close.immediate | previous | 0.8447 → 0.8545 |
| block-close.total | previous | 15.2312 → 15.2545 |
| string-close.immediate | previous | 0.8753 → 0.8759 |
| string-close.total | previous | 12.0931 → 12.1250 |
| typing.immediate | tag | 0.3556 → 0.3321 |
| typing.total | tag | 1.6489 → 1.6235 |
| typing.immediate | previous | 0.3327 → 0.3321 |
| typing.total | previous | 1.6199 → 1.6235 |

</details>

The original P3b gate passed 10 of 14 rows. Its process exit was 1.

| P3b row | CPU ms | CPU limit | Wall p10 ms | Wall limit | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| typing.immediate | 0.3323 | 0.3731 | 0.2741 | 0.3029 | PASS |
| typing.total | 1.6240 | 1.7398 | 1.0532 | 1.1138 | PASS |
| newline-start.immediate | 0.7106 | 0.7858 | 0.6380 | 0.7039 | PASS |
| newline-start.total | 2.4798 | 3.1643 | 2.2907 | 2.9774 | PASS |
| newline-middle.immediate | 0.8695 | 0.8505 | 0.7950 | 0.7719 | REGRESSION |
| newline-middle.total | 3.6974 | 4.1764 | 3.4179 | 3.8800 | PASS |
| newline-end.immediate | 0.7478 | 0.7910 | 0.6785 | 0.7202 | PASS |
| newline-end.total | 3.3538 | 3.3901 | 3.0604 | 3.1817 | PASS |
| block-close.immediate | 0.8337 | 0.8609 | 0.7592 | 0.7646 | PASS |
| block-close.total | 15.2172 | 15.1841 | 14.5048 | 14.6996 | REGRESSION |
| string-close.immediate | 0.8738 | 0.8524 | 0.7984 | 0.7778 | REGRESSION |
| string-close.total | 12.0108 | 12.6545 | 11.4433 | 11.9293 | PASS |
| scroll | 0.1469 | 0.1490 | 0.1312 | 0.1343 | PASS |
| log | 0.5902 | 0.5880 | 0.5417 | 0.5398 | REGRESSION |

[P3b qualification and absolute readings](gutter-p3b.json)
