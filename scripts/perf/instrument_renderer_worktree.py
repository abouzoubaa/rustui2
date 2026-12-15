"""Add observer calls to a clean, detached measurement checkout. Never modifies a branch."""
import subprocess
import sys
from pathlib import Path


def instrument(root):
    def git(*args, **kwargs):
        return subprocess.run(["git", "-C", root, *args], capture_output=True, text=True, **kwargs)

    if git("symbolic-ref", "-q", "HEAD").returncode != 1:
        raise ValueError("expected a detached worktree")
    if git("status", "--porcelain", check=True).stdout:
        raise ValueError("expected a clean worktree")

    renderer = root / "crates/rustui-gpui-fast-apple/src/metal_renderer.rs"
    lab = root / "apps/rustui-lab/src/g0.rs"
    render_source = renderer.read_text()
    start = render_source.index("pub fn draw(&mut self, scene: &Scene)")
    commit = render_source.index("command_buffer.commit();", start)
    insertion = render_source.rindex("\n        if self.presents_with_transaction", start, commit)
    hook = """
        unsafe extern "C" {
            fn rustui_observe_presentation(drawable: *const std::ffi::c_void, buffer: *const std::ffi::c_void);
        }
        unsafe {
            rustui_observe_presentation(std::ptr::from_ref(&*drawable).cast(),
                                       std::ptr::from_ref(&*command_buffer).cast());
        }
"""
    lab_source = lab.read_text()
    for index, boundary in enumerate(("let start = Instant::now();", "let end_mach = gpui::fast_latency_tick();")):
        if lab_source.count(boundary) != 1:
            raise ValueError(f"ambiguous Lab measurement boundary: {boundary}")
        declaration = '\n        unsafe extern "C" { fn rustui_probe_boundary(index: u32); }' if index == 0 else ""
        lab_source = lab_source.replace(boundary, f"{boundary}{declaration}\n        unsafe {{ rustui_probe_boundary({index}); }}")
    renderer.write_text(render_source[:insertion] + hook + render_source[insertion:])
    lab.write_text(lab_source)


if __name__ == "__main__":
    instrument(Path(sys.argv[1]).resolve(strict=True))
