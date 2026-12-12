# Desktop foundation (DSK-01)

Refs #21. Starting baseline: `1f60366378de96669e22032ddbbe7173a9cdb84e`.
This is the minimal native host, not the selected alpha interaction model.

## Approved experience

The workspace user approved Conductor artifact
`e52d2b1d-6559-4287-835b-6732f13bc446`, revision **1**, before UI implementation.
Approval covers one resizable native window, initially 800 × 500 logical pixels,
with native titlebar controls and centered “Mythic” / “Desktop foundation” text.
Close the window to exit; use Cmd-W on macOS or Ctrl-W on Linux. The surface follows
system light/dark appearance. There is no project selector, authentication,
provider activity, persistence, text input or final navigation shell.

## Build and run

Install Rust **1.100.1**, rustfmt and Clippy. With rustup the checked-in
`rust-toolchain.toml` selects them automatically. With another Rust distribution,
verify `rustc --version` matches the pin; do not silently substitute another version.

```sh
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test -p mythic-core --locked
cargo build -p mythic-desktop --locked
cargo run -p mythic-desktop --locked
```

For a worktree-local untracked build directory, prefix Cargo commands with
`CARGO_TARGET_DIR=.context/target`. Dependencies require network access on the first
build. The host itself needs no login, `.mythic` directory, private repository
state, or provider credential. Run the built binary from an empty temporary
working directory to verify that boundary. The headless core import smoke test
links only `mythic-core` and the Rust standard library; it creates no GUI.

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

`crates/mythic-core/src/lib.rs` is an intentionally empty domain boundary. No
execution, storage or record contracts are invented here. `crates/mythic-desktop/`
owns platform initialization and presentation. Domain logic must remain independent
of GPUI and providers as later features add it. Factory and format-fixture tools
remain isolated, with their own lockfiles and manifests.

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

Direct dependencies are the official Zed GPUI `gpui` and `gpui_platform` crates,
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

## Verification and acceptance handoff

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

Manual checks: launch from an empty directory, inspect native window title,
resize/minimize/restore, close with native control and keyboard in separate runs,
verify process exit, test light/dark appearance and display scaling. Inspect
heading/static text in the accessibility tree and with actual assistive technology.
No editable input exists, so IME composition is not applicable to this host; DSK-03
owns real text interaction and Unicode input verification.

DSK-02 and DSK-03 still depend on UX-03. SEC-02 and SEC-04 still depend on
SEC-01. The foundation supplies no navigation, text editing, process isolation
or credential access contract.
