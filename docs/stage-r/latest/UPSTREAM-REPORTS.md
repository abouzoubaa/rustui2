# Upstream compatibility reports

## GPUI Fast 0.1.20 inspector macro (L-0179)

The doc-comment collector calls `trim_prefix(' ')`, which is unstable on the affected stable compiler. The foundation uses `strip_prefix(' ').unwrap_or(&line)` to remove at most one leading space and preserve unprefixed lines. The regression covers zero, one and two spaces and an empty line. The same fixture invokes Kit’s reflected `StyledExt::h_flex` on a Div and verifies centered alignment (L-0178). Run `python3 scripts/tests/test_foundation_inspector.py`.
