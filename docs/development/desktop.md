# Native desktop

## Does retry still keep the deadline? (MAP-03)

Refs #43. In the [deadline inspector](#why-keep-the-first-deadline-map-02),
choose **Compare**. The [approved comparison](../alpha/features/MAP-03.md#approved-design)
holds integrated main r2 at 10:00. A 09:45 retry of a 09:00 job with a one-hour
limit could extend the deadline to 10:45. This is a prediction in a fixed sample.

- Up and Down inspect records. B switches branches. F6 switches panes.
  Left and Right fold and unfold the focused section. P pins the exact
  revision in this window. Below 640 logical pixels, use **Compare** or
  Escape to return to the list. **Changes** returns to the original link.
- In **Try a change**, finish analysis, edit again or simulate missing events.
  **Replay sample** rebuilds the verified history. **Reset sample** clears
  comparison pins and starts again at retry r4. **Check access** reauthorizes
  the bundled sample only.

### MAP-03 verification

Base `ce4cc4b3799ad5b1ca28a241b3d45e0756a3e7f0`. The three input trees matched
the [handoff](../alpha/features/MAP-03.md#prerequisite-artifacts). Tested trees
were core `15e1a9384222dcf9446ad32798dc1eaae1283399`,
desktop `895a04878cb054810e97f30061e8aea7d57914c6` and
events `338e324f7d04b6f4807ecc7742ab85090801dcc6`.

The [comparison](../../crates/mythic-core/src/architecture/freshness.rs)
retains up to 64 source revisions per branch, including r3. An edit replaces
only that branch's working input and outstanding analysis. Finishing analysis leaves the
passing test at its original source. Only a matching, single-use work
identity can complete. The [window](../../crates/mythic-desktop/src/host/architecture/links/compare.rs)
also checks access and the inspection generation after waits. The sample
simulates analysis. It reads no project files, executes no provider work and
changes no decision, journal, authority, persistence or export contract.

| Criterion | Evidence and limits |
| --- | --- |
| AC-01 | The [independent rescan](../../crates/mythic-core/tests/freshness.rs) checked five targets after each prefix of all three interleavings. Retry edits preserved 31 r2, 28 r1 and 33 r1. Correcting 60 r1 and undoing it changed the link revision independently. |
| AC-02 | The X11 inspector compared main r2 with retry r4 and r5. After missing events, replay returned to r5. Tests preserved the exact pin, selection and earlier analysis. Returning to Changes restored focus and a Unicode draft. |
| AC-03 | Finishing analysis left the r3 passing check stale. The model rejected late r4 work after r5, duplicate completion, canceled work and results from before replay. |
| AC-04 | Keep-time r3 retained 10:00 and its own current check. Conflicting copies in either order fenced only the affected branch. Gaps and overflow stayed explicit. The [RUN-04 test](../../crates/mythic-events/tests/freshness.rs) reconciled 23 skipped notifications against 24 journal events. Only explicit facts matching history, sequence, task, operation revision and record changed the comparison. |
| AC-05 | AT-SPI exposed revision, state and freshness for all five rows, the selected source, held revision and sample history. Denial left a safe breadcrumb, status, explanation and access check. Event 7 establishes a transfer only. |
| AC-06 | The paired workload and desktop measurements below exercise bounded refresh. The physical display, live agent throughput and sustained production load remain unmeasured. |

Run the [verification commands](../alpha/features/MAP-03.md#verification-commands-and-procedures).
Rust 1.100.1 on macOS 27.3.1 arm64 passed the repository quality runner.
Linux arm64 passed 59 release tests. On Debian 13 with Mesa 25.0.7, Xvfb
and nested Weston 14.0.2 both exercised the comparison, branch switch, check
and F6 at 1× and 2×. X11 also exercised the single pane, disclosures, pins,
loading, empty state, recovery, revocation, access restoration and the
default cancellation replay. Fcitx5 with Anthy converted `toukyou` to 東京.
After comparison, the draft still copied as 東京. The Mac release process
launched, but native automation was unavailable. Mac interaction, scaling
and IME, Wayland IME, physical graphics and spoken screen reader feedback
remain unverified. Tree inspection alone cannot establish speech output.

### MAP-03 workload

Run the paired fixture from the repository root.

```sh
cargo test --manifest-path crates/mythic-events/Cargo.toml --release --locked \
  --test freshness -- --ignored --exact comparison_throughput --nocapture
```

Sample the test binary with `ps -o rss=` once a second. Each mode runs four
warmup bursts followed by 600 one-second bins.
Each burst creates a disposable journal, submits eight simulated jobs to
four slots, completes four, cancels four and verifies all 24 events. The
second mode also subscribes, holds the coalesced snapshot, compares facts
with replay and finishes both analyses. Count terminal jobs at burst end.
Queue depth is sampled after submission. Each burst ends with zero reserved
slots. RSS covers the test process, excluding the desktop.

On macOS arm64 the quiet run recorded 23,904 terminal jobs
(39.84/s, 119.52 events/s). With inspection, 22,040 jobs reached terminal
states (36.73/s, 110.20 events/s). That is **92.2%** of quiet throughput
against the proposed 90% floor. Post-submission depth stayed at four in
both modes. Peak RSS was 3,920 KiB quiet and 3,056 KiB with inspection,
with no sustained growth. RSS samples are approximate, aligned to seconds
1–600 and 602–1201 from process start. Builds and GUI tests overlapped
the run. Completion rates dropped to 24.13 and 22.40 jobs/s in minutes
five and six of inspection while the quality suite exercised the disk.
This trial cannot isolate the cost of inspection.

For input timing, the Linux release binary had SHA-256
`9ebe50064d79ba334910f6d622bbbf471e6af74910bf87ee5d7a6e78a867e3f7`.
During the second mode, XTest sent B again after each observed branch
switch in a 900 × 560 window on Xvfb 1600 × 1100 at 1×. After 20 warmups,
all 1,100 changes appeared. Measure from injection to the timeline pixel
at (500, 143) changing between orange and white, sampling every 450 µs.
Nearest-rank p95 / p99 were **20.27 / 22.31 ms**, maximum 25.13 ms.
Mesa's last 1,100 Vulkan frame intervals were **19.91 / 21.70 ms**.
The p95 interval exceeded 16.7 ms. This includes virtual display pacing.

A separate disposable build repeated those switches with a timer from
`FoundationView::render` entry to the deferred effect following the window
update, as in [DSK-02](#release-measurements). Its last 1,100 submission
times were **1.04 / 1.17 ms** p95 / p99, maximum 2.30 ms. Input and software
submission met the [provisional targets](../research/alpha-evaluation/README.md#predeclared-provisional-budgets).
Investigate presentation timing on supported displays before release.
Neither clock measures physical scanout.

## Why keep the first deadline? (MAP-02)

Refs #42. Run `cargo run --release --locked -p mythic-desktop -- --architecture`.
In Dispatch, choose **When do jobs expire?** and **Why keep the first deadline?**
For keyboard access use Cmd-K or Ctrl-K, search for `29 r1`, press Enter and
Tab to the deadline question. The [approved revision 5](../alpha/features/MAP-02.md#approved-design)
opens on the seven-day suggestion. The original map and cancellation replay
remain the two startup views.

- Use Up and Down to compare decisions. Left and Right fold and unfold the
  focused disclosure. F6 switches panes. Below 640 logical pixels, **Back to
  change** returns to the list. Option/Alt and Left or Right revisit a link.
  **Architecture** returns to the expiry inspector.
- P pins the exact decision and its route. E starts an inline correction.
  Choose a different relationship, give a reason and press Cmd-Enter or
  Ctrl-Enter in the editor. Escape cancels. Undo keeps the correction and
  its reason in **Link history**. This window holds eight edits including
  undone edits, 500 UTF-16 units per reason and 48 navigation steps.
- Use **Try a change** to inspect an unexplained rename, reload the sample
  or revoke access. **Check access** simulates fresh access to this bundled
  example only. Closing the window discards edits, drafts and pins.

### MAP-02 verification

Base `9f137365fcf88e1b28be68362dbf18f0b556e415`, core tree
`9de7b7e1f0390281a3b502272752a19ea2c9ad88`, desktop tree
`99acb91ed6abf895d89bbd7e767403bfa6df3c16`. Rust 1.100.1.
[Links](../../crates/mythic-core/src/architecture/links.rs) models one fixed
Dispatch dataset. Each key denotes one revision within that dataset.
[Desktop navigation](../../crates/mythic-desktop/src/host/architecture/links.rs)
uses a fresh inspection for each visit. Claims about adoption provide no
authority to act. The app has no new project reads, persistence, provider,
execution or export path.

| Criterion | Observed evidence |
| --- | --- |
| AC-01 | From change 40 r2, decision 31 r2 opens 40 r2 and 41 r1. X11 back and forward preserved the decision and pin. Escape from the list restored focus to the question on 29 r1. |
| AC-02 | X11 saved a correction to 63 r1. Undo restored Related and retained the agent source, revision 2, reason and Undone marker. Reload retained edits. Restart cleared them. |
| AC-03 | The fixture preserves explicit adoption on 31 r2, timestamp delegation on 32 r2 referencing grant 52 r1, and proposed 7 r1 and 33 r1. Missing, redacted and unavailable evidence remains unresolved. |
| AC-04 | Change 42 r1 showed Rationale unknown. Tests reject pinning or correcting a nonexistent link. |
| AC-05 | Both durations remained proposed in either visit order. Decision 34 r3 remains superseded by 31 r2. Conflicting copies of one revision block the test projection in either order. |
| AC-06 | Review 12 r1 supports policy 29 r1 and responsibility 25 r1. The header link 27 r1 concerns location. Event 7 supports one transfer at 28 r1. The 10:00 versus 10:45 example is untested intent. Denial removed excerpts, draft, pins and controls from the X11 accessibility tree. Late results and replay failed in tests. |
| AC-07 | Original and corrected records 60 r1 and 60 r2 retain exact endpoints and sources. Correcting a link to 33 r1 leaves it proposed. The screen rejects an unapproved batch in full. |

The [test-only projection](../../crates/mythic-core/tests/decision_links.rs)
screens all canonical bytes against the [synthetic v0 fixture](../../crates/mythic-core/tests/fixtures/decision-links.json).
Only literal Supports and Contradicts claims are portable. Related stays
local. The standalone inspector reported 15 valid records, unknown references
51 r1 and 53 r1, unavailable 52 r1 and redacted 56 r1. Run the
[verification commands](../alpha/features/MAP-02.md#verification-commands-and-procedures).

- macOS 27.3.1 arm64 passed formatting, locked workspace checks, Clippy with
  warnings denied, builds and 47 debug and release tests. The five standalone
  prerequisite suites passed 24 inventory, 15 audit, 16 capture, 23 relationship
  and 22 analysis cases. Both Mac modes launched during development. Mac
  accessibility actions reached the seven-day proposal through Relay.
- Linux arm64 passed 47 release tests. Graphical checks used Debian 13,
  Mesa 25.0.7, Xvfb and nested Weston 14.0.2. Both backends exercised 1×
  and 2×, search, focus switching and correction controls. X11 also covered
  the single pane, Tab, arrow keys, AT-SPI actions, Unicode paste and Fcitx5
  with Anthy converting `toukyou` to 東京. The saved text survived navigation,
  undo and access recovery. Ctrl-Enter from the list left the draft intact.
  The default replay still opened line 376 and recorded output on X11.
- Debian 12 with Mesa 22.3.6 showed a blank window. The IBus X11 bridge
  exited during composition on Debian 13. Repeat on physical Linux graphics,
  with a Wayland IME, and with working screen readers. Full Mac keyboard,
  scaling, composition and VoiceOver checks remain open. Accessibility
  tree inspection alone cannot confirm spoken feedback.

## Where do jobs wait? (MAP-08)

Refs #66. Run `cargo run --release --locked -p mythic-desktop -- --architecture`
to explore Dispatch. With no flag, Mythic still opens the cancellation replay.
The [approved design and scope](../alpha/features/MAP-08.md#approved-design)
cover the sample only. Nothing opens a project, contacts an agent or changes
an execution permission. Closing the window discards your list and suggestions.

1. Follow **Gateway** to **Relay** and **Dispatch**. Return to **Spool**.
   Expand **review.txt**, then open **Why Gateway came up**. The include
   links two files. **Gateway sent a job** shows one synthetic transfer.
   Neither tells you where jobs wait. The reviewer supplies that answer.
2. Pin versions 23 r1 and 25 r1. **Pin items** edits the list together.
   Escape cancels. **Rename** is optional. Pins point to exact versions
   and carry no claim about the architecture.
3. On Spool, choose **Suggest edit**, select Relay and give a reason.
   **Save suggestion** lets you inspect it. **Use this answer** asks for
   confirmation. Cancel, then confirm. **Try a change** can add a competing
   suggestion or restore the original files without replacing your choice.
   **Undo** returns to the previous answer and keeps your note.
4. With 23 r1 open, simulate renaming `north/queue.h`. The original path
   stays unresolved. The saved copy comes from the original input, never
   from `north/jobs.h`. Remove code access to hide both excerpts, including
   historical copies. Restore access to see them again.

Press Cmd-K on macOS or Ctrl-K on Linux. Try `queue.h`, `event 7` or `23 r1`.
Use arrows to compare answers, F6 to switch panes, Option/Alt with Left or
Right for history, and Escape to close a dialog or return to the map.
At 760 logical pixels or less, the map and inspector share one pane.
**Keyboard shortcuts** also offers high contrast. The window keeps up to
60 navigation steps and eight suggestions. The field limits are 100 UTF-16
units for search, 48 for the list name and 500 for each note.

### MAP-08 verification

Tested from `ac2355c6cfa0d42d47bba173fb2a2a5ee20cf41e` with Rust 1.100.1.
The tested Git trees are `0a2ace6c6de5b68a59d85beb61b5e1d5719720a0`
for core and `75c600ece919c7cde4b17905861909723afab4f2` for desktop.
Formatting, locked workspace checks, Clippy with warnings denied, builds,
tests and the factory quality runner passed on macOS. Both macOS and Linux
passed 36 release workspace tests and the locked relationship (23) and
analysis (22) suites. The only new direct dependency is the already locked
test-only SHA-2 implementation.

The [fixture checks](../../crates/mythic-core/src/architecture/tests.rs)
pin the exact MAP-05 records, annotations and five evidence inputs. The
relationship validator has its own Cargo workspace. A separate local test
used the [MAP-05 capture](../../crates/mythic-relationships/tests/relationships.rs)
and compared all 11 projected records to `Context::validate` and
`Checked::assertions` in both current and historical views. Repeat this
comparison before changing the fixture. The app needs no capture or disk
access to sample files at runtime.

| Criterion | Evidence and remaining checks |
| --- | --- |
| AC-01 | AT-SPI actions followed Gateway → Relay → Dispatch. Search opened 23 r1 and its exact source spans. The navigation test reaches every sample record. |
| AC-02 | X11 saved a Relay suggestion, canceled confirmation, confirmed it, and restored Spool with Undo. Tests retain the author’s reason, target revision, competitor and replacement. |
| AC-03 | X11 canceled and saved a batch, renamed pins with Unicode text and selected a complete emoji. File changes kept both pins and flagged the unresolved one. |
| AC-04 | Adding the simulated suggestion preserved the chosen Relay draft. Tests reject replay, stale confirmations and late restoration after denial. |
| AC-05 | X11 retained the original path, an explicit warning and the labeled saved copy after rename. |
| AC-06 | Denial removed both excerpts from the rendered inspector and AT-SPI tree. Restoration returned the original bytes without moving the inspection. |
| AC-07 | Linux keyboard, focus, accessible names and actions exercised below. Screen-reader announcements and the full Mac keyboard path remain open. |
| AC-08 | The window-local model has no execution or persistence interface. Restart returned to 25 r1 without pins or drafts. The default replay still opened line 376 and recorded output on X11 and Wayland. |

Linux used Debian 13.8 arm64, Mesa 25.0.7, Xvfb and nested Weston 14.0.2.
Both backends exercised F6 and search at 1× and 2×. At 1×, accessibility
actions also toggled high contrast. X11 checks included focus scrolling
at 375 × 440, the 760-pixel breakpoint and IBus/Anthy conversion of
`toukyou` to 東京 in search and a saved correction. Orca 48.1 logged the
preview status, then AT-SPI queries timed out. The adapter also emitted
signature warnings. Individual spoken names and actions remain unverified.
Repeat with a working screen reader, a Wayland IME and physical Linux graphics.

On macOS 27.3.1 arm64, both release modes launched. The initial architecture
window exposed relationship names, revisions and actions to macOS accessibility.
Automation subsequently lost the window. Verify keyboard exit, focus, scaling,
high contrast, composition and VoiceOver on a graphical Mac before acceptance.

## Inspect a cancellation (DSK-02)

Refs #22. Run `cargo run --release -p mythic-desktop --locked` to inspect a
fixed recording. The replay starts no processes and controls no live tasks.

The maintainer [approved Mythic Workbench revision 5](conductor://workspace?id=e6383bd4-94de-407d-98cb-3a3555b76a2b&session=ba4423a7-fd77-4d61-bbf4-f91c1631fe61)
(Conductor artifact `7760d6fd-8921-40dd-80f9-acad32c3b961`, SHA-256
`03ff2a79d638508359e42e27ffa536538011b17b7569a02c7a05d85fa22671bf`).
This replaces the [earlier presentation](../alpha/prototypes/agent-review-v3.html)
in the [pickup packet](../alpha/features/DSK-02.md#approved-experience).
Approval covers the light, source-first workbench, collapsible navigation,
history, keyboard commands, replay inspector, status comparison, simulated
edit, recorded output, selectable evidence and private draft. Ink is
`#1B1B1B`. Blue `#053FFC` identifies icons, actions and focus. The maintainer
[accepted the native implementation](conductor://workspace?id=e6383bd4-94de-407d-98cb-3a3555b76a2b&session=ba4423a7-fd77-4d61-bbf4-f91c1631fe61)
at local revision `4dd1ccfe9e07bb4e3407b1e750a356b33eebf29d` with the
[platform limits below](#platform-observations). The immutable
[core and tests](https://api.github.com/repos/panoptes-ai/mythic/git/trees/e7196bd29f50a06ae2b51cd737f38bb94da8102c) and
[desktop](https://api.github.com/repos/panoptes-ai/mythic/git/trees/484033ff5d3e92b9b3c816fca660d3297c3dc9ac)
identify the delivered implementation independently of commit squashing.
The delivery includes a fix to register each button hover style once.
The 2× Wayland opening screenshot matched the approved build byte for byte.

1. Start on **Access revoked**. The parent exited. The child was still present
   and escalation was denied. Compare **Parent exit** and **Verified exit**.
   Only the proposed label changes. Step with ← and → to see the new permission
   and independent exit check at lines 464–465.
2. Return to **Access revoked** at `tests/revocation.rs:455`. Open **lib.rs**,
   pin line 379, switch to **Disconnect** and inspect **Task isolation**.
   Escape returns to the caller. Unpin to follow the selected checkpoint.
3. Press Cmd-K on macOS, Ctrl-K on Linux, or / to jump. Try `lib.rs:376`,
   `@observe`, `>output` or `:455`. Select a test in **Output** to open its
   source. Use Up/Down and Page Up/Down in source, F6 to switch panes and
   Option/Alt with Left/Right for history. Drag the divider or focus it
   and use Left/Right to resize. Double-click to reset. The sidebar overlays
   the editor at 1,080 logical pixels or less. At 760 or less the inspector
   also opens over the editor. The keyboard icon lists shortcuts.
4. Choose **Simulate edit**, then **Review edit**. Compare the removed verification
   branch with the recording. Try **Inspect enclosing function** and **Read
   original function**. The edited outcome stays unknown. **Clear simulation**
   restores the tested version.
5. Edit and keep a follow-up. Change the proposal and reopen the draft. In
   **Evidence**, review the selected checkpoint and copy explicitly if desired.
   Close with Cmd-W or Ctrl-W. Relaunch to start with an empty session.

### Keyboard and text input (DSK-03)

Use F6 to reach the current checkpoint. Tab moves to the selected proposal.
Left and Right change the selection inside either group. F6 returns to source.
Use **High contrast** in the status bar or run `>contrast` in Jump. This
setting lasts for the current window. The desktop controls display scaling.

Tab and Shift-Tab stay inside a dialog and skip unavailable actions. Escape
returns to the opener. If resizing removed it, the workbench explains the
return to source. In **Draft follow-up**, Shift with an arrow extends the
selection. Dismiss an edit, change the proposal and reopen **Resume draft**
to continue from the original proposal. **Keep draft** is unavailable for
blank, composing or already kept text. **Revert edits** restores the last
kept text or the initial proposal.

In **Evidence**, select the exact text you want. **Select text** selects
the whole recording. Only Cmd-C or Ctrl-C copies it. See the
[tested paths and platform limitations](#dsk-03-verification).

### What the review can establish

Use the [alpha review guide](../alpha/developer-experience.md#refine-each-revision)
to check everyday navigation and product judgment separately. For a future
comparison with the earlier replay, interrupt a pinned assertion with a
lookup and a revision change. History should reduce repeated
searches on return. Record time, commands, wrong turns, focus and draft
loss. Returning to the wrong revision or treating a preview as evidence
fails the exercise regardless of speed. No comparative user result is claimed.

Could a user safely infer that the job had finished? At line 455 the answer
is no. The child is still present at line 456. Changing the label leaves
both observations intact.

The [waiting task example](../alpha/product-judgment.md#two-diffs-one-product-question)
adds a separate scheduler fixture at `77aaf97`. A reserved slot there and a
surviving child here come from different runs. The native replay includes only
the process evidence. To check a proposed fix across both changes, use one
revision and one launch with a single slot. Disconnect after acknowledgment,
recover and retry. Compare the visible label with independent exit evidence,
verify no overlap and count starts of the next eligible job. Whether the user
understood the wait needs its own observation. None of those combined checks
has run here. Keep this exposed example out of scored sessions.

## Build and run

Install Rust **1.100.1**, rustfmt and Clippy. With rustup the checked-in
`rust-toolchain.toml` selects them automatically. With another Rust distribution,
verify `rustc --version` matches the pin; do not silently substitute another version.

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --locked
cargo run --release -p mythic-desktop --locked
```

For a worktree-local untracked build directory, prefix Cargo commands with
`CARGO_TARGET_DIR=.context/tmp/desktop-target`. Dependencies require network
access on the first build. The host itself needs no login, `.mythic` directory,
private repository state or provider credential. Run the built binary from an empty temporary
working directory to verify that boundary. The headless core test suite
links only `mythic-core` and the Rust standard library. It creates no GUI.

The [embedded asset source](../../crates/mythic-desktop/src/host/icons.rs)
recognizes only fixed icon names and the wordmark. No image path comes from
a file under inspection. The wordmark is subject to the [separate branding
notice](../../branding/NOTICE.md). To build without the reserved artwork,
supply your own PNG (about 2.77:1) at `branding/mythic-blue-on-white.png`
or change the single `WORDMARK` include to your own asset before building.

### macOS

Install full Xcode, accept its license and select its developer directory with
`xcode-select` if needed. A Metal-capable GPU and graphical desktop session are
required. The selected GPUI `runtime_shaders` feature compiles bundled Metal
source at startup using the OS API; a separately downloaded Metal compiler is not
needed for this configuration. Xcode's SDK/Clang are still needed to build native
bindings. Runtime shader compilation can add startup latency; this foundation
claims no performance-budget pass.

### Linux

The initial CI build target is Ubuntu 24.04 x86_64, with Wayland and X11 backends.
Install these development packages (Ubuntu names):

```sh
sudo apt-get update
sudo apt-get install -y clang cmake pkg-config libfontconfig1-dev libfreetype-dev \
  libwayland-dev libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libx11-dev \
  libx11-xcb-dev libxcb-xkb-dev libxcb-randr0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libvulkan-dev mesa-vulkan-drivers
```

Launch in a real graphical session with the appropriate `WAYLAND_DISPLAY` or
`DISPLAY`, and a functioning Vulkan-capable driver. GPUI 0.3 uses its wgpu Linux
renderer. Installed packages and a passing CI build do not prove GPU/display
compatibility. Software Vulkan can help diagnose renderer initialization but does
not establish a supported hardware configuration.

## Troubleshooting

- `metal shader compilation failed` / missing Metal Toolchain: the default upstream
  build compiles Metal offline. Use this repository's enabled `runtime_shaders`
  feature; if deliberately switching to offline compilation, install the Xcode
  Metal Toolchain using `xcodebuild -downloadComponent MetalToolchain` first.
- SDK, Clang or linker failures: verify Xcode selection on macOS, or install the
  Linux development packages above. Preserve the first Cargo diagnostic.
- `no Linux display is configured`: start from a graphical session. Do not set
  dummy display values to bypass the guard. CI explicitly checks exit status 1.
- `unset GPUI_HEADLESS`: run `env -u GPUI_HEADLESS cargo run -p mythic-desktop --locked`
  in your graphical session. GPUI 0.3 on Linux treats even an empty value or
  `0` as a request for an invisible window. The desktop rejects this with exit
  status 1 before starting GPUI.
- `display connection failed` (exit 1): launch from a terminal in the current
  graphical session. Check the named variable against that session. A nonempty
  `WAYLAND_DISPLAY` takes precedence over `DISPLAY`. For a relative Wayland socket
  check `XDG_RUNTIME_DIR` too. If you intended to use X11, confirm the X server
  is reachable and unset any stale `WAYLAND_DISPLAY` for this launch.
- `Cannot open Mythic's window`: check session/GPU prerequisites. The host returns
  failure rather than keeping an invisible process running after a returned
  window-open error. Check the graphics driver with `vulkaninfo` if installed.
  Host diagnostics omit backend payloads and display values.

## Architecture and trust boundaries

[Inspection](../../crates/mythic-core/src/inspection.rs) keeps selection,
evidence and inspected revision separate from the current revision and its
support. Returning to a bookmark restores focus only for the same target.
Back and forward retain up to 70 locations, including the selected case,
checkpoint, file or output, pin, wrap and scroll position. A new jump drops
the forward branch. Traveling restores no previous access or current state.
Lookups must match the target, current revision and generation. Resetting the
simulation, changing case or leaving the dialog invalidates outstanding work.
The window owns the lookup and replay tasks. Normal operation has no replay timer.

[Journal and Viewer](../../crates/mythic-core/src/replay.rs) are a finite
measurement fixture. The background producer checks whole batches and retains
all accepted IDs in a fixed 600,000-element array. The viewer shares one pending
snapshot and one waker. Wakes happen outside the slot lock. Closing the viewer
rejects further batches. This provides no durable event or authority contract.
RUN-04 owns durable events.

The [desktop host](../../crates/mythic-desktop/src/host.rs) indexes two
compile-time source snapshots and renders visible lines. Change `375677b`
introduced the gate. The [recorded run](https://github.com/panoptes-ai/mythic/tree/45dfad242b47992bb64f2c3cf4f8c64916837e41/crates/mythic-revocation)
at `45dfad2` passed 18 local tests using controlled helpers and disposable Git
repositories on macOS arm64. It establishes no result for the proposed labels,
simulated edit or provider behavior. To verify both snapshots from the root, run

```sh
for file in src/lib.rs tests/revocation.rs; do
  git show "45dfad242b47992bb64f2c3cf4f8c64916837e41:crates/mythic-revocation/$file" |
    cmp - "crates/mythic-desktop/src/host/recording/$(basename "$file").txt" || exit 1
done
```

Search accepts up to 100 UTF-16 units and the draft up to 1,200. A native
handler belongs to one focused editor session. Queries can report adjusted
ranges. Edits reject reversed, out-of-bounds or split-surrogate ranges.
Navigation and deletion use extended grapheme clusters. Cancelling preedit
restores the replaced span and selection. Oversized commits leave the
previous text intact. Working and kept drafts live in the window.

Paste accepts one plain text entry. The workbench ignores metadata, file
lists and mixed items. The evidence builder takes only the recorded case
and checkpoint. It registers no native editor. Only an explicit copy or
cut writes selected text. The OS clipboard, input method and accessibility
services are outside the window's privacy boundary. Accessibility clients
can read the open field and selection, including a private draft.

The user launches the trusted binary. GPUI, OS fonts, display servers and graphics
drivers form the rendering/native-code trust boundary; Rust does not sandbox
these dependencies. This host opens no repository files, starts no children, reads
no credentials and configures no HTTP client or provider. Linux startup checks for
a nonempty display variable and the absence of `GPUI_HEADLESS`. For named displays,
GPUI starts without a display and the host awaits one fallible connection before
opening the window. A launcher-supplied Wayland socket (`WAYLAND_SOCKET`) needs
GPUI's initial connection path, which can still panic on backend failure.

Closing the sole window quits the event loop. The loop owns the detached close
subscription and startup tasks. A connection or window error stops the loop.
The host reports success only after the window opens.

## Dependency review

DSK-03 directly uses the already locked
[`unicode-segmentation` 1.14.0](https://github.com/unicode-rs/unicode-segmentation)
with default features, MIT or Apache-2.0. The registry checksum matched.
There is no build script or runtime dependency. Cargo changed only the
desktop dependency list. The 2026-12-29 `cargo audit` reported no finding
for this crate. It flagged existing Linux dependencies `zbus` 5.19.0 and
6.6.0 for RUSTSEC-2026-0724 and retained five unmaintained notices.
The GPUI dependency graph needs a separate reviewed update.

DSK-02 added only the local `mythic-core` path dependency. Its external direct
dependencies were the official Zed GPUI `gpui` and `gpui_platform` crates,
exactly **0.3.0**, Apache-2.0, published from upstream revision
`531fd5df2f7fb9c6f8406f885c5254dfa5755ba9` (registry `.cargo_vcs_info.json`).
Source/examples reviewed: `hello_world.rs`, `on_window_close_quit.rs`, `a11y.rs`,
platform selection and Apple shader build script. `Cargo.lock` records registry
checksums and transitive resolution. No Git dependency or unpinned Git patch is
introduced. Rust 1.100.1 matches the existing factory toolchain and resolves and
builds this GPUI release locally.

Default features are disabled. Enabled platform features: `font-kit`, `wayland`,
`x11`, `runtime_shaders`. Screen capture, hot reload, inspector and GPUI test
support are not requested. Upstream platform dependencies still have substantial
transitive native code; disabling a feature is not a security isolation claim.
Build scripts execute with developer/CI permissions: notably GPUI Apple binding
and shader generation, fontconfig/Freetype system linking, Wayland generation,
wgpu and ordinary Rust configuration/proc-macro scripts. Review the complete graph
with `cargo metadata --locked --format-version 1` and `cargo tree --locked -e features`.

`cargo audit` on 2026-12-09 found zero known vulnerabilities in 638 lockfile
packages, with five **unmaintained** notices: `paste` (RUSTSEC-2024-0436),
`ttf-parser` (RUSTSEC-2026-0192), `zbus_names` (RUSTSEC-2026-0371), `zvariant`
(RUSTSEC-2026-0370), and `zvariant_derive` (RUSTSEC-2026-0372). These are retained
upstream dependencies, not suppressed findings; replacing them requires upstream
compatibility work. Metadata licenses offer permissive choices (MIT/Apache/BSD,
Unicode, ISC, Zlib, CC0) except three MPL-2.0 packages; preserve MPL notices/source
obligations when distributing. This is a development host, not a completed release
license or security audit. REL-04 owns distribution compliance.

## Startup verification

CI builds macOS 15 and Ubuntu 24.04, runs formatting, locked workspace check,
Clippy, headless core test and linked desktop build. To repeat the Linux smoke
test after the build, install `xvfb xauth xdotool fonts-dejavu-core` and run the
“Verify Linux startup and keyboard exit” step in
[desktop.yml](../../.github/workflows/desktop.yml) from the repository root.
It uses a private X server, fresh home and empty project. Missing or empty
display settings, `GPUI_HEADLESS` (empty or `1`), an invalid X11 address, a
missing Wayland socket and unavailable Vulkan and OpenGL drivers must each
produce the expected diagnostic and exit 1. The test also checks that the
supplied display marker stays out of the log. With normal settings the
test waits for a visible Mythic window owned by the launched process, focuses
it, sends Ctrl-W and requires exit 0. A 30-second timeout fails the test.

## DSK-03 verification

The [approved input revision](../alpha/features/DSK-03.md#approved-input-design)
keeps the DSK-02 replay and navigation. The candidate on
`97cf110086e25239b930215d995424d8d4046a53` has desktop tree
`a293f89312e227b4c367d84160cd5998318a6db1` and lockfile blob
`292b2074fd8aff5714369d328d0667228230f66a`. Compare with
`git rev-parse HEAD:crates/mythic-desktop HEAD:Cargo.lock`.
On 2026-12-29 the [maintainer accepted the implementation and confirmed
completing the platform checks](conductor://workspace?id=93eed60d-ca24-41da-8037-5606c9632753&session=87770b53-1133-4c7f-ae34-aff90c4569ba)
at `4e7c66629b469ee4872ca7dc4244c05c8d90c8d7` for
[DSK-03](https://github.com/panoptes-ai/mythic/issues/23).
That confirmation covered the workbench as a whole. It supplied no additional
per-platform versions, screen-reader announcements or input traces. The
observations below come from the separate engineering runs. The
[release support matrix](https://github.com/panoptes-ai/mythic/issues/53)
still requires evidence for each supported configuration.

On 2026-12-29 with Rust 1.100.1, all five
[workspace commands](../alpha/features/DSK-03.md#verification-commands-and-procedures),
the locked release build and the [quality runner](../engineering/rust-quality.md)
exited 0 on macOS. Linux built and tested the same sources in release mode
with `--frozen`. Both platforms passed 14 core and 14 desktop tests.

| Criterion | Observed behavior and remaining evidence |
| --- | --- |
| AC-01 | On X11 and Wayland at 1× and 2×, F6 reached Access revoked. Tab, Left and Right focused the proposal and changed only the preview. Jump to `lib.rs:379`, pin, change checkpoint and return with F6 kept line 379. Checked high contrast and Ctrl-W exit 0. |
| AC-02 | X11 round-tripped multiline text, combining accents, joined emoji and Japanese. Three Backspaces after `é👩‍💻東京` left the combining sequence intact. The previous build left part of the emoji. At 99 and 1,199 units, pasting a two-unit emoji preserved the text and caret and exposed a limit alert. Selecting one unit and retrying reached 100 and 1,200. Tests also reject malformed native ranges. IME limitations follow below. |
| AC-03 | X11 at both scales with `--measure-held` preserved a backward selection at offsets 21–23 across a resize to 680 logical pixels and reopening at 375. Escape returned to pinned source with a visible explanation when the caller disappeared. Tab and Shift-Tab wrapped past disabled Keep. Wayland at 2× retained the pin during the replay. The EX-4 return and late lookup tests passed. |
| AC-04 | [REL-04](../alpha/features/REL-04.md#verification) tracks unverified VoiceOver and Orca combinations. Use the keyboard sequence above with high contrast where usable. For a text-only route to the recorded assertions, open [revocation.rs](../../crates/mythic-revocation/tests/revocation.rs#L434-L466) in an accessible editor. This covers the recording only. |
| AC-05 | AT-SPI exposed selected Access revoked, modal dialogs, non-actionable Keep, read-only Evidence, pending lookup and the unavailable notification. Focus stayed on Close and return until Tab reached Read original function. X11 reported field text, caret and backward selection through the Text interface. See the disabled-state limitation below. |
| AC-06 | On an isolated X11 clipboard, tested distinct draft and unrelated markers with a simulated edit. Selecting, cutting and pasting in Evidence left the clipboard unchanged. Explicit copy returned exactly `45dfad242b47992bb64f2c3cf4f8c64916837e41`. The full brief excluded both markers and the simulation. Copy after dismissal had no effect. A new process opened the initial proposal. |

To repeat the dismissal check on X11, edit a draft under **Parent exit**,
select the last word backwards, then send Escape, X, Y and Z at 1 ms
intervals. Switch to **Verified exit** and reopen the draft. The original
proposal, entire draft and selected word survived without the extra letters.
Starting a lookup, dismissing it and opening Jump at 50 ms intervals left
Jump focused after the 450 ms lookup deadline.

### Platform limits and recovery

- **Linux** used Debian 13.8 arm64, Xvfb, nested Weston 14.0.2 and Mesa
  25.0.7 software rendering. Repeat with `GPUI_X11_SCALE_FACTOR=1` and
  `2`, or the equivalent Weston output scale. Five 23-character X11 draft
  trials at 30 ms per key during replay matched exactly. The earlier
  [short-input failure](#platform-observations) remains unexplained.
- **Japanese input** used X11, IBus 1.5.32 and Anthy 1.5.17. In fresh
  sessions open Jump directly or activate Draft follow-up via AT-SPI.
  Type `toukyou` and press Space. Escape returned 東京 to とうきょう,
  then a second Escape restored the empty search or selected proposal.
  In separate trials Return committed 東京 in both fields. After using
  Jump to open Draft, some trials stalled at とうきょう or produced short
  input. Verify the text before keeping it. Direct activation and pasting
  plain text worked. The nested Wayland session lacked a Japanese IME path.
- **Screen readers** used Orca 48.1 with AT-SPI 2.56.2. On both backends
  the speech log reached “Mythic frame” without confirming control
  announcements. AT-SPI also reported disabled buttons as sensitive.
  Their names include “unavailable”, with no action or Tab stop. Inspect
  the tree separately from testing speech. A graphical retest with a
  working speech session and physical Linux graphics remains necessary.
- **macOS 27.3.1 arm64** launched the release replay from an empty working
  directory. The final bounded smoke run reached 9,000 records before
  the harness timeout (124). Native automation was unavailable. Keyboard
  exit, focus, scaling, Japanese composition and VoiceOver still need a
  graphical run. Use the tested Linux keyboard route for inspection.

## DSK-02 verification

The candidate started at `c8af3bfd8e96b0ff8a86e6302610bc2b30d4cda4` and
was rebased onto `2d7a924e106dc18abf01898f43740fd2a8e38a91` for the updated
[alpha objective](../alpha/README.md#developer-experience). The update
preserves the [approved native scope](../alpha/developer-experience.md#design-handoff).
The DSK-01 workspace inputs matched `2c982d1`. The UX-03 and revocation trees
matched the [pickup packet](../alpha/features/DSK-02.md#verification-commands-and-procedures).
Both source comparisons above passed. To identify the exact tested code without
including this report in its own revision, run
`git rev-parse HEAD:crates/mythic-core/src HEAD:crates/mythic-desktop`. The trees were
`2df310d8b20ddaf681627f2884df4c2805221a3c` and
`484033ff5d3e92b9b3c816fca660d3297c3dc9ac` respectively.

| Criterion | Evidence on this candidate |
| --- | --- |
| AC-01 | X11 kept `lib.rs:379` pinned through a checkpoint change, Disconnect, Task isolation, Escape and divider resize. Enter reopened isolation from the restored focus. History tests cover the 70-location limit, branch invalidation and restoration of a pin and viewport without restoring older support. |
| AC-02 | Review edit showed the missing check at 376–377 and explicitly unknown outcome. Clear simulation restored `45dfad2`. Returning kept the selected source available. |
| AC-03 | [Core tests](../../crates/mythic-core/tests/inspection.rs) stalled the viewer for 600,000 IDs and received one final snapshot. A counted waker fired once across two publications. Duplicates, gaps, corrupt batches, overflow and a dropped viewer left committed records unchanged. Ctrl-W exited during a burst. |
| AC-04 | X11 showed an unavailable edited function and reopened the **original** implementation. Tests reject late and repeated lookups after a reset or case change and preserve the anchor across missing baselines and invalidations. |
| AC-05 | The simulated version stays separate from the tested source and output. The EX-4 test keeps b1 selected and E2 on a1 through a return with current access revoked. A regression test rejects swapped process and queue results even for the same proposal and generation. A separate X11 selection reader confirmed the copied disconnect brief contained the tested revision and omitted the draft and simulated result. |
| AC-06 | See the release measurements below. These are software-rendered fixture results. Hardware presentation and independent provider throughput remain open. |

### Platform observations

- **macOS 27.3.1, Apple M4 Pro, arm64, Metal.** Rust 1.100.1. Formatting,
  locked all-target check, Clippy with warnings denied, debug and release builds,
  14 core tests, six desktop tests and the [quality runner](../engineering/rust-quality.md)
  passed. Launched the release executable from an empty directory. Checked
  rendering at 2× and inspected the accessible heading, selected palette item,
  splitter, proposal, controls and numbered source lines. Arrows moved from
  455 to 464 and back. Cmd-K, Down and Return opened `lib.rs:379`. Option-Left
  returned to 455. Activating **Parent exit** changed the proposed status
  while the child remained live in the recording. Right restored **Verified
  exit**. Escape and Return reopened task isolation. Cmd-W exited with code 0.
- **Debian 13.8 arm64, Mesa 25.0.7 software Vulkan, GPUI wgpu.** Same Rust
  version. The first Linux CI run caught a GPUI debug assertion on duplicate
  hover registration. Reproduced it locally before the fix. After separating
  primary and standard button styles, both debug and release builds passed
  all 20 tests, the seven Xvfb startup denials and Ctrl-W exit 0. Also opened
  the draft and edit dialogs in both builds. Exercised 1320 × 810, 800 × 500
  and 375 × 580. Shrinking initially removed the focused checkpoint and made
  F6 unreachable. After restoring lost focus to the editor, F6 opened and
  dismissed the narrow inspector with line 464 preserved. Checked pinning,
  wrap, divider drag, arrow resize, double-click reset, out-of-range search,
  output-to-test jumps, back and forward and reopening an edited draft with
  its selection. Latin accents, Greek and CJK round-tripped exactly through
  the isolated clipboard. One fast synthetic debug input during compilation
  returned 20 of 23 expected UTF-16 units. A slower retry and five more
  trials per build at the original 30 ms key delay under replay load returned
  the exact text. The cause of the short input is unresolved. The DejaVu-only
  image lacked the CJK glyph.
  Nested Weston at 1× and 2× handled arrows, Ctrl-K, `lib.rs:376`, Return
  and Ctrl-W exit 0.
- **Outstanding.** Verify on physical Linux graphics, exercise screen-reader
  announcements and compose, cancel and commit text with a real IME. UTF-16
  range, surrogate, marked text and over-limit tests cover the model only.
  RUN-04 still needs a reviewed durability and backpressure plan.
  REL-01 still needs the event stream, provider and mapping prerequisites
  and an independent mixed-workload baseline.

### Release measurements

Build once with `cargo build --release -p mythic-desktop --locked`. From a
fresh home and empty working directory with a private X11 display, run the
same executable in each mode. Keep the default window visible and focused.
Use a fresh display for each run. For example, inside the test display on
Linux, with `desktop` set to the absolute executable path, run

```sh
mode=held  # repeat for navigation and quiet
"$desktop" "--measure-$mode" 2>"$mode.log" &
pid=$!
while kill -0 "$pid" && ! grep -q '^complete ' "$mode.log"; do
  awk '/^VmRSS:/ { print $2 }' "/proc/$pid/status" >>"$mode.rss"
  sleep 1
done
# Wait for frame_us in viewer modes, then close the window with Ctrl-W.
wait "$pid"
```

The [opt-in workload](../../crates/mythic-desktop/src/host/workload.rs)
warms up for five seconds, then emits 100 consecutive IDs every 100 ms
for ten minutes. Quiet runs the producer without a subscriber. Held keeps
the inspected checkpoint. Navigation cycles it on each delivered snapshot.
Each `sample` gives elapsed milliseconds, records processed and whether the
one snapshot slot was occupied at that instant. Require 600 samples and
`complete true 600000` after comparison with the full sequential reference.
The last field on that line is elapsed microseconds. Measure RSS in KiB
once a second starting at window focus. The per-mode and frame summaries
give count, p95 and p99 in microseconds using nearest ranks.

The GPUI clock starts at delivery for updates or immediately before the
navigation action. The frame clock starts in the view's render method. Both
end at the deferred effect after the window update. This measures software
submission. Use a separate test for key-to-visible latency.

For that test, run another `--measure-held` process in its own Xvfb display
with `-screen 0 1280x1024x24 -fbdir` pointing to a private directory. Move
the window to (0, 0) and the pointer to (1, 1). Resize to 800 × 500.
Press Left and Right once to establish keyboard focus. After six seconds,
alternate `xdotool key --delay 0 Left` and `Right` every 100 ms for 1,200
actions. Start each monotonic timer before invoking xdotool. Poll the XWD
framebuffer every 250 µs until the backgrounds at (577, 241) and (647, 241)
exchange focused RGB (220, 230, 255) and idle RGB (250, 250, 250). Fail on a
missing transition within two seconds. Verify the initial colors before use.
This includes process launch and sampling overhead. It excludes physical
display scanout. All 1,200 transitions appeared, with **20.64 ms p95**,
**22.66 ms p99** and 35.27 ms maximum.

### Results against the provisional UX-01 budgets

The Debian arm64 container ran on the M4 Pro with 14 virtual CPUs and 7.65 GiB
of memory. The display was Xvfb 1280 × 1024 at 1× with software rendering.
There is no physical refresh measurement. All modes used the same executable
with SHA-256 `8f8ab46b857b0ca7fdf4d27b1aeb8a3dec50836629578c66c203e4e40aab69a1`.
In each trial the three modes ran concurrently in separate Xvfb sessions
with 1200 × 810 windows. The first trial overlapped the key test, other
GUI checks and builds. We repeated the same workload without those jobs
after the first trial missed the provisional p95 frame target. These are
paced fixture measurements. Host contention and the changed window size
preclude a speed comparison with the earlier design.

| Trial | Mode | IDs/s | Active frames | Delivery to submission p95 / p99 (ms) | Frame p95 / p99 (ms) | RSS after warmup / peak / end (MiB) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| First | Quiet | 999.997 | 0 measured | — | — | 187.8 / 231.8 / 231.8 |
| First | Held | 999.995 | 6,000 | 27.06 / 38.20 | 18.29 / 28.13 | 188.6 / 202.9 / 202.9 |
| First | Navigation | 999.992 | 6,000 | 32.38 / 44.34 | 19.03 / 31.13 | 188.6 / 232.5 / 232.4 |
| Repeat | Quiet | 999.996 | 0 measured | — | — | 188.2 / 231.8 / 231.8 |
| Repeat | Held | 999.989 | 6,000 | 25.32 / 29.06 | 10.54 / 14.23 | 188.2 / 232.0 / 232.0 |
| Repeat | Navigation | 999.991 | 6,000 | 28.47 / 32.50 | 14.00 / 17.04 | 188.9 / 232.4 / 232.4 |

The [provisional targets](../research/alpha-evaluation/README.md#predeclared-provisional-budgets)
are 100 / 200 ms for input and 16.7 / 33.3 ms for frames. The key trial met
both input targets. The first trial exceeded the p95 frame target in both
views and met the p99 target. The repeat met both frame targets.
The trials do not isolate the cause of the difference. [REL-01](../alpha/features/REL-01.md)
must investigate the miss on supported hardware before release signoff.
Both viewers retained over 99.99% of quiet throughput against the 90% target.
Every mode produced 600 samples and retained all 600,000 IDs in order.
Pending depth peaked at zero in quiet and one with either viewer.

In the first trial RSS rose by about 44 MiB in quiet and navigation and
14 MiB in held. Heap transparent huge pages grew from zero to 80, 82 and
20 MiB respectively in `/proc/$pid/smaps`. RSS varied by less than 0.03 MiB
over the final 60 samples in each mode. In the repeat, RSS rose about
44 MiB and heap transparent huge pages reached 80 MiB in each mode. The
final 60 RSS samples again varied by less than 0.03 MiB in each mode.
These software-rendered trials cannot establish long-term memory use on
deployment hardware or provider throughput.

## Foundation evidence (DSK-01)

Refs #21. Starting baseline `1f60366378de96669e22032ddbbe7173a9cdb84e`.
The workspace user approved Conductor artifact
`e52d2b1d-6559-4287-835b-6732f13bc446`, revision **1**, before UI implementation.
It covered one resizable native window, initially 800 × 500 logical pixels,
with native titlebar controls and centered “Mythic” / “Desktop foundation” text.
The foundation followed system appearance and had no editable controls.

On 2026-12-12 the workspace user accepted [the desktop implementation](https://github.com/panoptes-ai/mythic/tree/2c982d1fb24cd19c525e8161d18a0365dde8a85d)
and the software-rendered Linux GUI results for DSK-01. The X11 and Wayland
checks exercise a real GPUI window, keyboard input and process exit. They establish
the foundation lifecycle only. [REL-04](../alpha/features/REL-04.md#verification)
must verify the packaged application on physical Linux graphics hardware before
release. Hardware compatibility, performance and assistive technology support
remain unverified by these Linux checks.

| Criterion | Foundation evidence |
| --- | --- |
| AC-01 | Native macOS launch and keyboard exit plus X11 and Wayland launches and Ctrl-W exit on Linux |
| AC-02 | Headless `cargo test -p mythic-core --locked` passed on both platforms |
| AC-03 | Seven startup failures returned 1 with the expected recovery diagnostics. A subsequent normal launch succeeded |
| AC-04 | The matrix below distinguishes tested configurations from build targets and unverified platforms |
| AC-05 | Rust and GPUI pins, lockfile, platform setup instructions and source notices checked |
| AC-06 | Both systems launched from empty working directories without provider configuration |

| Configuration | Status |
| --- | --- |
| macOS 27.2.1 arm64, local Metal desktop | Locked build, launch and Cmd-W exit 0 at Retina 2×. [Earlier resize and native-close evidence](../../crates/mythic-desktop/evidence/README.md) |
| macOS 15 GitHub runner | Build target; result recorded by CI, not a GUI claim |
| Ubuntu 24.04 x86_64 | CI build target; real X11/Wayland GUI smoke pending |
| Debian 13 arm64, Xvfb and Mesa 25.0.7 llvmpipe | Locked build, startup denials and Ctrl-W exit 0. Separate visual check at 800 × 500 and 615 × 389. Virtual X11 only |
| Debian 13 arm64, Weston 14.0.2 nested in Xvfb | Ctrl-W exit 0 over both a named Wayland socket and an inherited connection. Software rendering only |
| Other Linux configurations and macOS hardware/versions | Unverified |
| Windows, mobile, web | Outside this host's supported scope; diagnostic exit only |

The foundation supplied no navigation, text editing, process isolation or
credential access contract. DSK-03 owns general text and accessibility primitives.
