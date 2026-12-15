"""Prepare the common equal-action workload in a new detached worktree."""

import argparse
from pathlib import Path
import subprocess

TAG = "b9a7a5040188eb7ff44677c3e7476fdb8022e594"
CALENDAR_HEAD = "e7ded2022bbeeb269d16e2693b08592dd46dda77"
RUNNER = Path("apps/rustui-lab/src/g0/headless.rs")
BENCH = Path("apps/rustui-lab/benches/headless.rs")
FIXTURE = RUNNER.with_name("headless_calendar.rs")


def replace_once(source, old, new):
    if source.count(old) != 1:
        raise ValueError(f"Expected one fixture anchor {old!r}")
    return source.replace(old, new)


def source_at(repo, revision, path):
    return subprocess.check_output(
        ["git", "-C", repo, "show", f"{revision}:{path}"], text=True
    )


def install(repo, worktree, revision):
    if worktree.exists() or worktree.is_relative_to(repo):
        raise ValueError("Choose a new worktree outside the repository")
    subprocess.run(
        ["git", "-C", repo, "worktree", "add", "--detach", worktree, revision], check=True
    )
    runner = (worktree / RUNNER).read_text()
    if revision == TAG:
        anchor = '#[path = "headless_warm.rs"]'
        runner = replace_once(runner, anchor, '#[path = "headless_calendar.rs"]\nmod calendar;\n' + anchor)
        anchor = '    if path == "typing-warm" || path == "typing-warm-verify" {'
        runner = replace_once(runner, anchor, '''    if matches!(path, "calendar" | "calendar-wide") {
        calendar::run(iterations, path == "calendar-wide");
        return;
    }
''' + anchor)
    anchor = '    if path == "typing-warm" || path == "typing-warm-verify" {'
    runner = replace_once(runner, anchor, '''    if matches!(path, "calendar-equal" | "calendar-wide-equal") {
        calendar::equal_actions(iterations, path == "calendar-wide-equal");
        return;
    }
''' + anchor)
    (worktree / RUNNER).write_text(runner)
    usage = worktree / BENCH
    ending = "typing-retention>" if revision == TAG else "typing-retention|calendar|calendar-wide>"
    usage.write_text(replace_once(usage.read_text(), ending,
        "typing-retention|calendar|calendar-wide|calendar-equal|calendar-wide-equal>"))

    fixture = source_at(repo, CALENDAR_HEAD, FIXTURE)
    fixture = replace_once(fixture, "pub(super) fn run(iterations: usize, wide: bool) {", '''pub(super) fn run(iterations: usize, wide: bool) {
    run_navigation(iterations, wide, false);
}

pub(super) fn equal_actions(iterations: usize, wide: bool) {
    run_navigation(iterations, wide, true);
}

fn run_navigation(iterations: usize, wide: bool, equal_actions: bool) {''')
    fixture = replace_once(fixture, "    assert!(iterations", '''    let keys: &[&str] = if equal_actions { &["right", "left"] } else { &NAVIGATION };
    let day = if equal_actions { 31 } else { 15 };
    assert!(iterations''')
    fixture = replace_once(fixture, "}, 1, 15)", "}, 1, day)")
    assert fixture.count("NAVIGATION.into_iter()") == 2
    fixture = fixture.replace("NAVIGATION.into_iter()", "keys.iter().copied()")
    anchor = "    for (index, batch) in samples.chunks_exact(BATCH).enumerate() {"
    fixture = replace_once(fixture, anchor, '''    if equal_actions {
        // The timed cycle crosses January/February. Confirm both actions through
        // the public binding outside the timers, including the reverse crossing.
        window.simulate_keystrokes("enter");
        window.simulate_keystrokes("left");
        window.update(|window, app| window.draw(app).clear(app));
        window.simulate_keystrokes("enter");
        window.update(|_, app| assert_eq!(owner.read(app).component().date, Some(date)));
    }

''' + anchor)
    (worktree / FIXTURE).write_text(fixture)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("revision", choices=[TAG, CALENDAR_HEAD])
    parser.add_argument("worktree", type=Path)
    args = parser.parse_args()
    root = Path(subprocess.check_output(["git", "rev-parse", "--show-toplevel"], text=True).strip())
    install(root, args.worktree.resolve(), args.revision)
