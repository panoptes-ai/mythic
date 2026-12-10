# macOS host smoke evidence

Refs #21. Captured 2026-12-09 on macOS 27.2.1 (26B131), arm64, local Retina
screen (2× backing scale), Rust 1.100.1, GPUI/gpui_platform 0.3.0.

- `desktop-initial.png`: actual native window, 800 × 500 logical content pixels.
- `desktop-resized.png`: native zoomed window; centered content stays visible.

These are application-only captures, not HTML prototype renders. No project,
credential or user file content is visible. The executable was built with
`CARGO_TARGET_DIR=.context/target cargo build -p mythic-desktop --locked`.
It also started from `.context/empty-project` with an empty environment except
`PATH=/usr/bin:/bin`, with no terminal error. That initial process was explicitly
terminated before the UI automation runs.

For native automation discovery only, the identical executable was copied into
an untracked `.context/Mythic.app` bundle with `CFBundleExecutable= mythic-desktop`,
`CFBundleIdentifier=ai.panoptes.mythic.dsk01-smoke`, `CFBundlePackageType=APPL` and
`NSHighResolutionCapable=true`. This test wrapper is not release packaging. All
screenshots and UI checks use that same binary; no test-only rendering path exists.

The macOS accessibility tree after rendering exposed:

```text
standard window Mythic
  container Mythic desktop foundation
    Heading Mythic
    text Desktop foundation
  close button
  full screen button (zoom action)
  minimize button
  text Mythic
```

Native zoom and restore were exercised. Native close was invoked through its
accessibility control; a subsequent `pgrep -fl mythic-desktop` returned no process.
Keyboard close was exercised but its exit was not independently measured in that
run. No full VoiceOver test, minimize/restore check, dark-mode check, alternate
scaling configuration or Linux graphical smoke is claimed. There is no editable
text/IME surface. No performance measurement or acceptance budget pass is claimed.

The exact tested commit and CI outcomes are linked in the PR. Do not treat these
screenshots as evidence for any later changed binary.
