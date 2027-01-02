// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

mod architecture;
mod editor;
mod field;
mod icons;
mod inspector;
mod panels;
mod workload;
mod workspace;

use gpui::{
    App, Bounds, Context, Div, ElementId, FocusHandle, FontWeight, KeyBinding, KeyDownEvent,
    MouseButton, Role, ScrollHandle, ScrollStrategy, Stateful, StyledText, Task, TitlebarOptions,
    UniformListScrollHandle, Window, WindowBounds, WindowOptions, actions, div, prelude::*, px,
    rgb, size,
};
use mythic_core::inspection::{File, History, Moment, Review, Revision, Scenario, Source, Support};
use std::{cell::Cell, process::ExitCode, rc::Rc, time::Duration};

use editor::{Book, Viewport};
use field::Field;
use icons::Icon;
use panels::{Draft, OptionRow};
use workspace::{Layout, Section, Split};

actions!(desktop, [CloseWindow]);

// The default Linux UI font ships regular and bold weights only.
const EMPHASIS: FontWeight = if cfg!(target_os = "linux") {
    FontWeight::BOLD
} else {
    FontWeight::SEMIBOLD
};
const BASE: u32 = 0xf8f8f8;
const PAPER: u32 = 0xffffff;
const LINE: u32 = 0xe5e5e6;
const TEXT: u32 = 0x1b1b1b;
const DIM: u32 = 0x616164;
const HOVER: u32 = 0xf0f0f1;
const SELECTED: u32 = 0xe9e9ea;
const BLUE: u32 = 0x053ffc;
const DISABLED: u32 = 0xb5b5bf;
const FIND: &str = if cfg!(target_os = "macos") {
    "⌘ K"
} else {
    "Ctrl K"
};
const LINE_KEY: &str = if cfg!(target_os = "macos") {
    "⌃ G"
} else {
    "Ctrl G"
};
const MONO: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else {
    "DejaVu Sans Mono"
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Palette,
    Keys,
    Draft,
    Brief,
    Isolation,
    Checks,
    Change,
}

#[derive(Clone, Copy)]
enum Action {
    Moment(Moment),
    Case(Scenario),
    Rule(bool),
    Go(Source),
    Follow(File),
    Output,
    Pin,
    Wrap,
    Expand,
    Contrast,
    Travel(bool),
    Cycle,
    Inspect,
    Section(Section),
    Resize(bool),
    Move(Source),
    Explorer,
    Edit,
    Open(Panel),
    Find(&'static str),
    Close,
    Keep,
    Revert,
    SelectText,
    Lookup,
    Original,
    Reset,
    Return,
}

struct FoundationView {
    architecture: Option<Box<architecture::State>>,
    focus: FocusHandle,
    input: FocusHandle,
    code: FocusHandle,
    inspector: FocusHandle,
    divider: FocusHandle,
    rules: [FocusHandle; 2],
    history: History<Viewport>,
    output_scroll: ScrollHandle,
    points: [FocusHandle; 3],
    previous: Option<mythic_core::inspection::ReviewReturn<FocusHandle>>,
    dismiss: FocusHandle,
    revert: FocusHandle,
    last: FocusHandle,
    review: Review,
    book: Book,
    early: bool,
    high_contrast: bool,
    lost_caller: bool,
    split: Split,
    scroll: UniformListScrollHandle,
    wrapped: gpui::ListState,
    panel: Option<Panel>,
    field: Field,
    draft: Draft,
    options: Vec<OptionRow>,
    choice: usize,
    menu_scroll: ScrollHandle,
    lookup: Option<Task<()>>,
    original: bool,
    workload: Option<workload::Workload>,
    _bounds: gpui::Subscription,
    _restore_focus: gpui::Subscription,
}

impl FoundationView {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut size = window.viewport_size();
        let bounds = cx.observe_window_bounds(window, move |view, w, cx| {
            if size != w.viewport_size() {
                if let Some(map) = &mut view.architecture {
                    if size.width > px(760.) && w.viewport_size().width <= px(760.) {
                        map.detail = view.inspector.contains_focused(w, cx);
                    }
                } else {
                    view.split.resized(size.width, w.viewport_size().width);
                    view.reveal(w);
                }
                size = w.viewport_size();
                cx.notify();
            }
        });
        let mut view = Self {
            architecture: (std::env::args_os().nth(1).as_deref()
                == Some(std::ffi::OsStr::new("--architecture")))
            .then(|| Box::new(architecture::State::new(cx))),
            _bounds: bounds,
            // A breakpoint can remove the focused control. Keep shortcuts
            // reachable without letting focus escape an open dialog.
            _restore_focus: cx.on_focus_lost(window, |view, w, cx| {
                if let Some(map) = &view.architecture {
                    map.restore(view, w, cx);
                } else if view.panel.is_some() {
                    view.dismiss.focus(w, cx);
                } else {
                    view.code.focus(w, cx);
                }
            }),
            focus: cx.focus_handle(),
            input: cx.focus_handle().tab_stop(true),
            code: cx.focus_handle().tab_stop(true),
            inspector: cx.focus_handle(),
            divider: cx.focus_handle().tab_stop(true),
            rules: std::array::from_fn(|i| cx.focus_handle().tab_stop(i == 1)),
            history: History::default(),
            output_scroll: ScrollHandle::new(),
            points: Moment::ALL.map(|m| cx.focus_handle().tab_stop(m == Moment::default())),
            previous: None,
            dismiss: cx.focus_handle().tab_stop(true),
            revert: cx.focus_handle().tab_stop(true),
            last: cx.focus_handle().tab_stop(true),
            review: Review::default(),
            book: Book::new(),
            early: false,
            high_contrast: false,
            lost_caller: false,
            split: Split::default(),
            scroll: UniformListScrollHandle::new(),
            wrapped: gpui::ListState::new(0, gpui::ListAlignment::Top, px(20.)),
            panel: None,
            field: Field::default(),
            draft: Draft::default(),
            options: Vec::new(),
            choice: 0,
            menu_scroll: ScrollHandle::new(),
            lookup: None,
            original: false,
            workload: workload::Workload::start(window, cx),
        };
        if view.architecture.is_none() {
            view.reveal(window);
        }
        view
    }

    fn edge(&self) -> gpui::Rgba {
        rgb(if self.high_contrast { 0x484848 } else { LINE })
    }

    fn secondary(&self) -> gpui::Rgba {
        rgb(if self.high_contrast { TEXT } else { DIM })
    }

    fn moment(&self) -> Moment {
        self.review.run.inspected().evidence
    }
    fn case(&self) -> Scenario {
        self.review.run.inspected().selection
    }
    fn edited(&self) -> bool {
        self.review.run.current().0 == Revision::Simulated
    }

    fn select(&mut self, case: Scenario, moment: Moment, w: &Window) {
        self.review.select(case, moment);
        if !self.review.pinned && !self.review.output {
            self.reveal(w);
        }
    }

    fn focus_source(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if Layout::new(&self.split, w).small {
            self.split.inspect = Some(false);
        }
        self.code.focus(w, cx);
    }

    fn focus_replay(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.split.max = false;
        self.split.inspect = Some(true);
        self.points[self.moment() as usize].focus(w, cx);
    }

    fn act(&mut self, action: Action, w: &mut Window, cx: &mut Context<Self>) {
        if matches!(
            action,
            Action::Keep | Action::Revert | Action::SelectText | Action::Close
        ) && self.panel.is_none()
        {
            return;
        }
        // An obscured control can still receive an accessibility activation.
        // It must never redirect a pending lookup or replace the private field.
        if let Some(panel) = self.panel
            && !matches!(
                (panel, action),
                (_, Action::Close)
                    | (Panel::Palette, Action::Find(_))
                    | (
                        Panel::Isolation,
                        Action::Go(Source {
                            file: File::Test,
                            line: 411
                        })
                    )
                    | (Panel::Checks, Action::Output)
                    | (Panel::Draft, Action::Keep | Action::Revert)
                    | (Panel::Brief, Action::SelectText)
                    | (
                        Panel::Change,
                        Action::Lookup | Action::Original | Action::Return | Action::Reset
                    )
            )
        {
            return;
        }
        self.lost_caller = false;
        let layout = Layout::new(&self.split, w);
        if matches!(
            (self.panel, action),
            (Some(Panel::Isolation), Action::Go(_)) | (Some(Panel::Checks), Action::Output)
        ) {
            self.close(w, cx);
        }
        if matches!(
            action,
            Action::Moment(_)
                | Action::Case(_)
                | Action::Follow(_)
                | Action::Output
                | Action::Go(_)
        ) {
            self.history.record(&self.review, self.viewport());
        }
        match action {
            Action::Travel(forward) => {
                let viewport = self.viewport();
                if let Some(position) = self.history.travel(forward, &mut self.review, viewport) {
                    self.restore(position);
                    self.focus_source(w, cx);
                }
            }
            Action::Moment(m) => {
                self.select(self.case(), m, w);
                self.focus_replay(w, cx);
            }
            Action::Case(case) => {
                self.select(case, self.moment(), w);
                self.focus_replay(w, cx);
            }
            Action::Rule(early) => {
                self.early = early;
                self.rules[usize::from(!early)].focus(w, cx);
            }
            Action::Follow(file) => {
                self.review.follow(file);
                self.reveal(w);
                self.focus_source(w, cx);
            }
            Action::Go(source) | Action::Move(source) => {
                self.review.jump(source);
                self.reveal(w);
                self.focus_source(w, cx);
            }
            Action::Output => {
                self.review.output = true;
                self.output_scroll.set_offset(Default::default());
                self.focus_source(w, cx);
            }
            Action::Pin => {
                if self.review.output {
                    self.review.output = false;
                    self.reveal(w);
                }
                self.review.toggle_pin();
                if !self.review.pinned {
                    self.reveal(w);
                }
            }
            Action::Wrap => {
                self.split.wrap = !self.split.wrap;
                self.reveal(w);
            }
            Action::Contrast => self.high_contrast = !self.high_contrast,
            Action::Expand => {
                self.split.max = !self.split.max;
                self.reveal(w);
                self.code.focus(w, cx);
            }
            Action::Cycle if self.inspector.contains_focused(w, cx) => self.focus_source(w, cx),
            Action::Cycle => self.focus_replay(w, cx),
            Action::Resize(right) => {
                self.split
                    .resize(layout.width, layout.right + if right { -12. } else { 12. });
                self.reveal(w);
            }
            Action::Section(section) => self.split.toggle(section),
            Action::Explorer => {
                self.split.max = false;
                self.split.files = Some(!layout.files);
            }
            Action::Inspect if layout.inspect => {
                self.split.inspect = Some(false);
                self.focus_source(w, cx);
            }
            Action::Inspect => self.focus_replay(w, cx),
            Action::Edit if !self.edited() => self
                .review
                .run
                .advance(Revision::Simulated, Support::Removed),
            Action::Edit => self.open(Panel::Change, w, cx),
            Action::Open(p) => self.open(p, w, cx),
            Action::Find(prefix) => {
                if self.panel.is_none() {
                    self.open(Panel::Palette, w, cx);
                } else {
                    self.focus_new_input(w, cx);
                }
                self.field = Field::new(prefix.into());
                self.field.end();
                self.filter();
            }
            Action::Close => self.close(w, cx),
            Action::Keep => {
                if self.draft.can_keep(&self.field) {
                    self.draft.saved = Some(self.field.text.clone());
                    self.input.focus(w, cx);
                }
            }
            Action::Revert if !self.draft.can_revert(&self.field) => return,
            Action::Revert => {
                self.field = Field::new(self.draft.baseline().to_owned());
                self.focus_new_input(w, cx);
            }
            Action::SelectText => {
                self.field.select_all();
                self.input.focus(w, cx);
                w.notify_text_selection_changed(&self.input);
            }
            Action::Lookup => {
                self.dismiss.focus(w, cx);
                if let Some(ticket) = self.review.run.begin_lookup() {
                    let timer = cx.background_executor().timer(Duration::from_millis(450));
                    self.lookup = Some(cx.spawn(async move |view, cx| {
                        timer.await;
                        let _ = view.update(cx, |view, cx| {
                            if view.panel == Some(Panel::Change)
                                && view.review.run.finish_lookup(ticket, Support::Unavailable)
                            {
                                cx.notify();
                            }
                        });
                    }));
                }
            }
            Action::Original => {
                self.original = true;
                self.dismiss.focus(w, cx);
            }
            Action::Reset => {
                self.review.run.advance(Revision::Tested, Support::Recorded);
                self.close(w, cx);
            }
            Action::Return => {
                self.close(w, cx);
                self.focus_replay(w, cx);
            }
        }
        // History can restore a different checkpoint as well as a viewport.
        let selected = self.moment() as usize;
        rove(&mut self.points, selected);
        rove(&mut self.rules, usize::from(!self.early));
        if layout.overlay
            && layout.files
            && matches!(
                action,
                Action::Go(_)
                    | Action::Follow(_)
                    | Action::Inspect
                    | Action::Cycle
                    | Action::Travel(_)
                    | Action::Case(_)
                    | Action::Moment(_)
                    | Action::Output
            )
        {
            self.split.files = Some(false);
        }
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let k = &event.keystroke;
        let key = k.key.as_str();
        if self.input.is_focused(w) {
            if self.field.composing() {
                return;
            }
            if self.field_key(event, w, cx) {
                cx.stop_propagation();
                return;
            }
        }
        if self.architecture.is_some() {
            self.architecture_key(event, w, cx);
            return;
        }
        let layout = Layout::new(&self.split, w);
        let command = k.modifiers.platform || k.modifiers.control;
        let typed = k.key_char.as_deref().unwrap_or(key);
        let action = match key {
            "tab" => {
                let first = if self.panel == Some(Panel::Palette) {
                    &self.input
                } else {
                    &self.dismiss
                };
                let last = match self.panel {
                    Some(Panel::Keys) => &self.dismiss,
                    Some(Panel::Draft) if !self.draft.can_keep(&self.field) => {
                        if self.draft.can_revert(&self.field) {
                            &self.revert
                        } else {
                            &self.input
                        }
                    }
                    _ => &self.last,
                };
                if self.panel.is_some() && k.modifiers.shift && first.is_focused(w) {
                    last.focus(w, cx);
                } else if self.panel.is_some() && !k.modifiers.shift && last.is_focused(w) {
                    first.focus(w, cx);
                } else if k.modifiers.shift {
                    w.focus_prev(cx);
                } else {
                    w.focus_next(cx);
                }
                cx.stop_propagation();
                return;
            }
            "escape" if self.panel.is_some() => Action::Close,
            "up" | "down" if self.panel == Some(Panel::Palette) && !self.options.is_empty() => {
                let n = self.options.len();
                self.choice = (self.choice + if key == "down" { 1 } else { n - 1 }) % n;
                self.menu_scroll.scroll_to_item(self.choice);
                cx.notify();
                cx.stop_propagation();
                return;
            }
            "enter" if self.panel == Some(Panel::Palette) && self.input.is_focused(w) => {
                let Some(row) = self.options.get(self.choice) else {
                    return;
                };
                let action = row.action;
                self.close(w, cx);
                action
            }
            _ if self.panel.is_some() => return,
            "k" if command => Action::Open(Panel::Palette),
            "g" if k.modifiers.control && !k.modifiers.alt => Action::Find(":"),
            "left" | "right" if k.modifiers.alt => Action::Travel(key == "right"),
            "f6" => Action::Cycle,
            "escape" if layout.overlay && layout.files => Action::Explorer,
            "escape" if self.split.max => Action::Expand,
            "escape" if layout.small && layout.inspect => Action::Inspect,
            "escape" if layout.inspect => {
                self.points[self.moment() as usize].focus(w, cx);
                return;
            }
            _ if command || k.modifiers.alt => return,
            _ if typed == "/" => Action::Open(Panel::Palette),
            _ if typed == ":" => Action::Find(":"),
            _ if typed == "@" => Action::Find("@"),
            _ if typed == ">" => Action::Find(">"),
            _ if k.modifiers.shift => return,
            "left" | "right" if self.divider.is_focused(w) => Action::Resize(key == "right"),
            "left" | "right" if self.rules.iter().any(|r| r.is_focused(w)) => {
                Action::Rule(key == "left")
            }
            "left" | "right" if !self.split.max => {
                Action::Moment(self.moment().step(key == "right"))
            }
            "up" | "down" | "pageup" | "pagedown"
                if self.code.is_focused(w) && !self.review.output =>
            {
                let src = self.review.source;
                let by = if key.starts_with("page") { 12 } else { 1 };
                let line = if key.ends_with("up") {
                    src.line.saturating_sub(by).max(1)
                } else {
                    (src.line + by).min(self.book.lines(src.file).len())
                };
                Action::Move(Source { line, ..src })
            }
            _ => return,
        };
        cx.stop_propagation();
        self.act(action, w, cx);
    }
}

// For explicitly tracked controls, GPUI reads the tab stop from the handle.
fn rove(group: &mut [FocusHandle], selected: usize) {
    for (i, handle) in group.iter_mut().enumerate() {
        if handle.tab_stop != (i == selected) {
            *handle = handle.clone().tab_stop(i == selected);
        }
    }
}

fn row() -> Div {
    div().flex().items_center()
}
fn column() -> Div {
    div().flex().flex_col()
}
fn label(s: impl Into<gpui::SharedString>) -> Div {
    div().text_color(rgb(DIM)).child(s.into())
}

// The pinned AT-SPI adapter can report disabled buttons as sensitive.
// Include the state in the name and register neither focus nor activation.
fn unavailable(id: &'static str, name: &'static str) -> Stateful<Div> {
    row()
        .id(id)
        .role(Role::Button)
        .aria_label(format!("{name}, unavailable"))
        .a11y_synthetic_children(|tree| tree.parent_node().set_disabled())
}

fn button(
    id: impl Into<ElementId>,
    name: impl Into<gpui::SharedString>,
    action: Action,
    cx: &Context<FoundationView>,
) -> Stateful<Div> {
    let name = name.into();
    control(id, name.clone(), action, cx).child(name)
}

fn control(
    id: impl Into<ElementId>,
    name: impl Into<gpui::SharedString>,
    action: Action,
    cx: &Context<FoundationView>,
) -> Stateful<Div> {
    control_base(id, name, action, cx)
        .hover(|s| s.bg(rgb(HOVER)))
        .active(|s| s.bg(rgb(SELECTED)))
        .focus_visible(|s| s.border_color(rgb(BLUE)))
}

fn primary_control(
    id: &'static str,
    name: &'static str,
    action: Action,
    cx: &Context<FoundationView>,
) -> Stateful<Div> {
    control_base(id, name, action, cx)
        .font_weight(EMPHASIS)
        .bg(rgb(BLUE))
        .text_color(rgb(PAPER))
        .hover(|s| s.bg(rgb(0x0435d6)))
        .active(|s| s.bg(rgb(0x032cae)))
        .focus_visible(|s| s.border_color(rgb(TEXT)))
}

// GPUI permits only one hover registration per element.
fn control_base(
    id: impl Into<ElementId>,
    name: impl Into<gpui::SharedString>,
    action: Action,
    cx: &Context<FoundationView>,
) -> Stateful<Div> {
    row()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .justify_center()
        .rounded_sm()
        .border_1()
        .border_color(gpui::transparent_black())
        .px(px(7.))
        .h(px(26.))
        .flex_none()
        .text_size(px(12.))
        .gap(px(6.))
        .on_click(cx.listener(move |view, _, w, cx| view.act(action, w, cx)))
}

impl Render for FoundationView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(run) = &mut self.workload {
            run.on_render(cx);
        }
        let mut root = column()
            .id("inspection")
            .role(Role::Application)
            .aria_label("Mythic · Agent cancellation")
            .track_focus(&self.focus)
            .on_action(|_: &CloseWindow, w, _| w.remove_window())
            .on_key_down(cx.listener(Self::key))
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(rgb(PAPER))
            .when(cfg!(target_os = "linux"), |d| d.font_family("DejaVu Sans"))
            .text_color(rgb(if self.high_contrast { 0 } else { TEXT }))
            .text_size(px(12.))
            .line_height(px(18.));
        if let Some(map) = &self.architecture {
            return map.render(self, root, window, cx);
        }
        let layout = Layout::new(&self.split, window);
        root = root.child(self.workspace(layout, cx).id("workspace").when(
            self.panel.is_some(),
            |d| {
                d.role(Role::Group)
                    .a11y_synthetic_children(|tree| tree.parent_node().set_hidden())
            },
        ));
        if let Some(panel) = self.panel {
            root = root.child(self.dialog(panel, cx));
        }
        root
    }
}

#[cfg(target_os = "macos")]
fn run_application(launch: impl FnOnce(&mut App) + 'static) {
    gpui_platform::application()
        .with_assets(icons::Assets)
        .run(launch);
}

#[cfg(target_os = "linux")]
fn run_application(launch: impl FnOnce(&mut App) + 'static) {
    use gpui::{GraphicalEnvironment, WindowingRequest};

    let mut environment = GraphicalEnvironment::detect();
    let configured = |value: &std::ffi::OsString| !value.is_empty();
    let wayland = environment.wayland_display.as_ref().is_some_and(configured);
    if !wayland && !environment.x11_display.as_ref().is_some_and(configured) {
        eprintln!(
            "Cannot open Mythic: no Linux display is configured. Launch from a graphical Wayland/X11 session with a working GPU driver. See docs/development/desktop.md#troubleshooting."
        );
        return;
    }

    // GPUI 0.3 treats even an empty override as headless. Its window would
    // open successfully without a surface or a way for the user to close it.
    if std::env::var_os("GPUI_HEADLESS").is_some() {
        eprintln!("Cannot open Mythic: unset GPUI_HEADLESS to launch the desktop window.");
        return;
    }

    let display = if wayland {
        // Only GPUI's initial connection can consume a launcher-provided socket.
        if std::env::var_os("WAYLAND_SOCKET").is_some() {
            gpui_platform::application()
                .with_assets(icons::Assets)
                .run(launch);
            return;
        }
        // GPUI removes this from the environment when constructing the platform.
        environment.activation_token = std::env::var("XDG_ACTIVATION_TOKEN")
            .ok()
            .filter(|s| !s.is_empty());
        "WAYLAND_DISPLAY"
    } else {
        "DISPLAY"
    };

    // GPUI 0.3 panics on initial connection errors. Attach once through its
    // fallible API instead, before creating any window or querying displays.
    gpui_platform::application()
        .with_assets(icons::Assets)
        .with_windowing(WindowingRequest::Headless)
        .run(move |cx| {
            let connection = cx.request_windowing(WindowingRequest::Windowed(environment));
            cx.spawn(async move |cx| {
                if connection.await.is_err() {
                    // Report the setting, never its value or the backend error.
                    eprintln!(
                        "Cannot open Mythic: display connection failed. Check {display} in your \
                         graphical session. See docs/development/desktop.md#troubleshooting."
                    );
                    cx.update(|cx| cx.quit());
                    return;
                }
                cx.update(launch);
            })
            .detach();
        });
}

pub fn run() -> ExitCode {
    let status = Rc::new(Cell::new(ExitCode::FAILURE));
    let window_status = status.clone();
    run_application(move |cx: &mut App| {
        #[cfg(target_os = "macos")]
        let close_key = "cmd-w";
        #[cfg(target_os = "linux")]
        let close_key = "ctrl-w";
        cx.bind_keys([KeyBinding::new(close_key, CloseWindow, None)]);
        // Application-lifetime subscription: quit after the sole window closes.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let initial = cx
            .primary_display()
            .map_or(size(px(800.), px(500.)), |display| {
                let screen = display.visible_bounds().size;
                size(
                    (screen.width - px(80.)).clamp(px(360.), px(1320.)),
                    (screen.height - px(80.)).clamp(px(320.), px(810.)),
                )
            });
        let bounds = Bounds::centered(None, initial, cx);
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("Mythic".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| {
                cx.new(|cx| {
                    let view = FoundationView::new(window, cx);
                    view.focus.focus(window, cx);
                    view
                })
            },
        );
        // One finite startup task, owned by the application event loop. No
        // entity borrow crosses the window-creation await.
        cx.spawn(async move |cx| {
            match result.await {
                Ok(_) => {
                    window_status.set(ExitCode::SUCCESS);
                    cx.update(|cx| cx.activate(true));
                }
                Err(_) => {
                    // Do not echo backend payloads, which can contain host paths.
                    eprintln!("Cannot open Mythic's window. Check the display session, graphics drivers and OS dependencies in docs/development/desktop.md#troubleshooting.");
                    cx.update(|cx| cx.quit());
                }
            }
        }).detach();
    });
    status.get()
}
