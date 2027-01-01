// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use super::*;

#[derive(Clone, Copy)]
pub(super) enum Section {
    Scenarios,
    Files,
    Checkpoints,
}

#[derive(Default)]
pub(super) struct Split {
    pub files: Option<bool>,
    pub inspect: Option<bool>,
    pub max: bool,
    pub wrap: bool,
    collapsed: [bool; 3],
    size: Option<f32>,
    dragging: bool,
}

impl Split {
    pub fn resized(&mut self, before: gpui::Pixels, after: gpui::Pixels) {
        if (before <= px(1080.)) != (after <= px(1080.)) {
            self.files = None;
        }
        if (before <= px(760.)) != (after <= px(760.)) {
            self.inspect = None;
        }
    }

    pub fn toggle(&mut self, section: Section) {
        let state = &mut self.collapsed[section as usize];
        *state = !*state;
    }

    pub fn resize(&mut self, width: f32, requested: f32) {
        self.size = Some(requested.clamp(305., Layout::limit(width)));
    }
}

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub width: f32,
    pub compact: bool,
    pub small: bool,
    pub overlay: bool,
    pub files: bool,
    pub inspect: bool,
    pub right: f32,
    pub editor_width: f32,
    pub tab: f32,
    pub bar: f32,
    pub line: f32,
    left: f32,
}

impl Layout {
    fn limit(width: f32) -> f32 {
        (width * 0.52).clamp(305., 520.)
    }

    pub fn new(split: &Split, w: &Window) -> Self {
        let size = w.viewport_size();
        Self::at(split, size.width.into(), size.height.into())
    }

    fn at(split: &Split, width: f32, height: f32) -> Self {
        let small = width <= 760.;
        let overlay = width <= 1080.;
        let compact = height <= 616.;
        let files = !split.max && split.files.unwrap_or(!overlay);
        let inspect = !split.max && split.inspect.unwrap_or(!small);
        let (left, default) = if overlay {
            (203., 306.)
        } else if width <= 1240. {
            (186., 314.)
        } else if width < 1520. {
            (202., 338.)
        } else {
            (216., 362.)
        };
        let right = if small {
            width.min(365.)
        } else {
            split.size.unwrap_or(default).min(Self::limit(width))
        };
        let editor_width = width
            - if files && !overlay { left } else { 0. }
            - if inspect && !small { right } else { 0. };
        Self {
            width,
            compact,
            small,
            overlay,
            files,
            inspect,
            left,
            right,
            editor_width,
            bar: if compact { 40. } else { 44. },
            tab: if height <= 625. { 32. } else { 35. },
            line: if height <= 625. || small {
                19.
            } else if width <= 1240. {
                20.
            } else {
                21.
            },
        }
    }
}

pub(super) fn tool(
    id: &'static str,
    name: &'static str,
    icon: Icon,
    action: Action,
    cx: &Context<FoundationView>,
) -> Stateful<Div> {
    control(id, name, action, cx)
        .px_0()
        .w(px(26.))
        .child(icon.draw())
}

pub(super) fn arrow(
    id: &'static str,
    name: &'static str,
    icon: Icon,
    action: Action,
    enabled: bool,
    cx: &Context<FoundationView>,
) -> Stateful<Div> {
    if enabled {
        tool(id, name, icon, action, cx)
    } else {
        unavailable(id, name)
            .flex_none()
            .size(px(26.))
            .justify_center()
            .child(icon.draw().text_color(rgb(DISABLED)))
    }
}

impl FoundationView {
    fn toolbar(&self, l: Layout, cx: &Context<Self>) -> Div {
        let project = row()
            .flex_1()
            .min_w_0()
            .gap(px(5.))
            .child(icons::wordmark())
            .when(l.width > 920., |d| {
                d.child(label("/").text_color(rgb(0xb5b5bf)).text_size(px(15.)))
                    .child(
                        control(
                            "project",
                            "Inspect recorded run",
                            Action::Open(Panel::Checks),
                            cx,
                        )
                        .flex_shrink_1()
                        .min_w_0()
                        .px(px(4.))
                        .font_weight(EMPHASIS)
                        .child(div().truncate().child("mythic-revocation"))
                        .child(Icon::Down.draw().size(px(13.))),
                    )
            })
            .child(div().flex_1())
            .when(!l.small, |d| {
                d.child(arrow(
                    "back",
                    "Go back",
                    Icon::Left,
                    Action::Travel(false),
                    self.history.can_go(false),
                    cx,
                ))
                .child(arrow(
                    "forward",
                    "Go forward",
                    Icon::Right,
                    Action::Travel(true),
                    self.history.can_go(true),
                    cx,
                ))
            });
        let search = control(
            "find",
            "Jump to file or command",
            Action::Open(Panel::Palette),
            cx,
        )
        .aria_keyshortcuts(FIND)
        .h(px(27.))
        .w(px(if l.width <= 590. {
            27.
        } else if l.width <= 920. {
            250.
        } else {
            (l.width * 0.28).min(470.)
        }))
        .child(Icon::Search.draw())
        .when(l.width > 590., |d| {
            d.bg(rgb(BASE))
                .border_color(self.edge())
                .justify_start()
                .text_color(self.secondary())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child("Jump to file or command"),
                )
                .child(
                    label(FIND)
                        .text_size(px(10.5))
                        .px(px(4.))
                        .line_height(px(16.))
                        .bg(rgb(PAPER))
                        .border_1()
                        .border_color(self.edge())
                        .rounded_sm(),
                )
        });
        let tools = row()
            .justify_end()
            .gap(px(3.))
            .when(!l.small, |d| d.flex_1())
            .child(
                tool(
                    "files",
                    "Toggle sidebar",
                    Icon::Sidebar,
                    Action::Explorer,
                    cx,
                )
                .aria_expanded(l.files),
            )
            .child(
                tool(
                    "inspect",
                    "Toggle inspector",
                    Icon::Rail,
                    Action::Inspect,
                    cx,
                )
                .aria_expanded(l.inspect),
            )
            .when(l.width > 590., |d| {
                d.child(div().mx(px(7.)).h(px(16.)).w(px(1.)).bg(self.edge()))
            })
            .child(
                control(
                    "evidence",
                    "View recorded evidence",
                    Action::Open(Panel::Brief),
                    cx,
                )
                .border_color(self.edge())
                .font_weight(EMPHASIS)
                .h(px(27.))
                .child(Icon::Sheet.draw())
                .when(!l.overlay, |d| d.child("Evidence")),
            )
            .child(
                primary_control("draft", self.draft.label(), Action::Open(Panel::Draft), cx)
                    .h(px(27.))
                    .ml(px(3.))
                    .child(Icon::Pencil.draw().text_color(rgb(PAPER)))
                    .when(!l.small, |d| d.child(self.draft.label())),
            );
        row()
            .flex_none()
            .h(px(l.bar))
            .px(px(10.))
            .gap(px(8.))
            .border_b_1()
            .border_color(self.edge())
            .child(project)
            .child(search)
            .child(tools)
    }

    fn explorer(&self, l: Layout, cx: &Context<Self>) -> Stateful<Div> {
        let group = |section: Section, title: &'static str, children: Div| {
            let expanded = !self.split.collapsed[section as usize];
            column()
                .flex_none()
                .mb(px(13.))
                .child(
                    control(title, title, Action::Section(section), cx)
                        .aria_expanded(expanded)
                        .justify_start()
                        .h(px(25.))
                        .px(px(3.))
                        .gap(px(4.))
                        .text_color(self.secondary())
                        .font_weight(EMPHASIS)
                        .text_size(px(10.5))
                        .child(
                            if expanded { Icon::Down } else { Icon::Next }
                                .draw()
                                .size(px(12.)),
                        )
                        .child(title),
                )
                .when(expanded, |d| d.child(children))
        };
        let item = |name: &'static str, icon: Icon, action, selected| {
            control(name, name, action, cx)
                .justify_start()
                .h(px(27.))
                .gap(px(8.))
                .aria_selected(selected)
                .when(selected, |d| d.bg(rgb(SELECTED)).font_weight(EMPHASIS))
                .child(icon.draw().size(px(14.)))
                .child(name)
        };
        let scenarios = column()
            .child(item(
                "Acknowledgment",
                Icon::Branch,
                Action::Case(Scenario::Acknowledgment),
                self.case() == Scenario::Acknowledgment,
            ))
            .child(item(
                "Disconnect",
                Icon::Unlink,
                Action::Case(Scenario::Disconnect),
                self.case() == Scenario::Disconnect,
            ))
            .child(item(
                "Task isolation",
                Icon::Layers,
                Action::Open(Panel::Isolation),
                false,
            ));
        let mut files = column();
        for (folder, name, file) in [
            ("src", "lib.rs", File::Gate),
            ("tests", "revocation.rs", File::Test),
        ] {
            files = files
                .child(
                    row()
                        .h(px(27.))
                        .px(px(8.))
                        .gap(px(8.))
                        .child(Icon::Folder.draw().size(px(14.)))
                        .child(folder),
                )
                .child(
                    div()
                        .ml(px(15.))
                        .border_l_1()
                        .border_color(self.edge())
                        .pl(px(5.))
                        .child(item(
                            name,
                            Icon::Braces,
                            Action::Follow(file),
                            !self.review.output && self.review.source.file == file,
                        )),
                );
        }
        let links = column().children(
            [
                ("Send request", 437),
                ("Deny escalation", 450),
                ("Find child", 456),
                ("Verify exit", 464),
            ]
            .into_iter()
            .map(|(name, line)| {
                item(
                    name,
                    Icon::Mark,
                    Action::Go(Source {
                        file: File::Test,
                        line,
                    }),
                    false,
                )
                .child(div().flex_1())
                .child(label(line.to_string()).font_family(MONO).text_size(px(11.)))
            }),
        );
        column()
            .id("sidebar")
            .role(Role::Navigation)
            .aria_label("Project")
            .w(px(l.left))
            .h_full()
            .flex_none()
            .overflow_y_scroll()
            .bg(rgb(BASE))
            .border_r_1()
            .border_color(self.edge())
            .p(px(6.))
            .child(group(Section::Scenarios, "SCENARIOS", scenarios))
            .child(group(Section::Files, "SOURCE FILES", files))
            .child(group(Section::Checkpoints, "CHECKPOINTS", links))
            .child(div().flex_1())
            .child(
                control(
                    "run",
                    "Recorded run, 18 tests passed",
                    Action::Open(Panel::Checks),
                    cx,
                )
                .border_t_1()
                .border_color(self.edge())
                .rounded_none()
                .h(px(48.))
                .justify_start()
                .child(Icon::Check.draw())
                .child(
                    column()
                        .child("18 tests passed")
                        .child(label("macOS arm64 · 4.28s").text_size(px(10.5))),
                )
                .child(div().flex_1())
                .child(Icon::Next.draw().size(px(11.))),
            )
    }

    fn status_bar(&self, l: Layout, cx: &Context<Self>) -> Div {
        let output = self.review.output;
        let (position, action) = if output {
            ("18 passed".to_string(), Action::Open(Panel::Checks))
        } else {
            (format!("Ln {}", self.review.source.line), Action::Find(":"))
        };
        row()
            .flex_none()
            .h(px(24.))
            .px(px(6.))
            .gap(px(7.))
            .bg(rgb(0xfafafa))
            .border_t_1()
            .border_color(self.edge())
            .text_size(px(11.))
            .text_color(self.secondary())
            .child(
                control(
                    "recording",
                    "Recorded run at 45dfad2",
                    Action::Open(Panel::Checks),
                    cx,
                )
                .text_size(px(11.))
                .h(px(22.))
                .px(px(5.))
                .child(Icon::Record.draw().size(px(13.)))
                .when(l.width > 450., |d| d.child("Recorded run ·"))
                .child(div().font_family(MONO).child("45dfad2")),
            )
            .when(l.width > 500., |d| {
                d.child(Icon::Lock.draw().size(px(13.))).child("Read only")
            })
            .when(l.width > 920., |d| {
                d.child(
                    control("switch", "Switch pane", Action::Cycle, cx)
                        .h(px(22.))
                        .text_size(px(11.))
                        .aria_keyshortcuts("F6")
                        .child(div().font_family(MONO).text_color(rgb(TEXT)).child("F6"))
                        .child("Switch pane"),
                )
            })
            .when_some(self.workload.as_ref(), |d, run| {
                d.child(format!("{} records", run.count))
            })
            .child(div().flex_1())
            .when(!l.small, |d| {
                d.child(if output {
                    "Recorded output"
                } else if self.review.pinned {
                    "Source pinned"
                } else {
                    "Following selection"
                })
            })
            .when(l.width > 1050. && !output, |d| d.child("Rust"))
            .child(
                button("contrast", "High contrast", Action::Contrast, cx)
                    .aria_toggled(self.high_contrast.into())
                    .h(px(22.))
                    .text_size(px(11.))
                    .when(self.high_contrast, |d| {
                        d.bg(rgb(0xdce6ff)).text_color(rgb(BLUE)).child("✓")
                    }),
            )
            .child(
                button("position", position, action, cx)
                    .font_family(MONO)
                    .h(px(22.))
                    .text_size(px(11.)),
            )
            .child(
                tool(
                    "keys",
                    "Keyboard shortcuts",
                    Icon::Keyboard,
                    Action::Open(Panel::Keys),
                    cx,
                )
                .h(px(22.)),
            )
    }

    fn splitter(&self, l: Layout, cx: &Context<Self>) -> Stateful<Div> {
        div()
            .id("split")
            .role(Role::Splitter)
            .aria_label("Resize inspector")
            .aria_numeric_value(l.right.into())
            .aria_numeric_value_step(12.)
            .aria_min_numeric_value(305.)
            .aria_max_numeric_value(Layout::limit(l.width).into())
            .track_focus(&self.divider)
            .tab_stop(true)
            .absolute()
            .right(px(l.right - 3.))
            .w(px(6.))
            .h_full()
            .cursor(gpui::CursorStyle::ResizeLeftRight)
            .hover(|s| s.bg(rgb(BLUE)))
            .focus_visible(|s| s.bg(rgb(BLUE)))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, e: &gpui::MouseDownEvent, w, cx| {
                    view.divider.focus(w, cx);
                    view.split.dragging = e.click_count == 1;
                    if !view.split.dragging {
                        view.split.size = None;
                        view.reveal(w);
                        cx.notify();
                    }
                }),
            )
    }

    fn end_drag(&mut self, _: &gpui::MouseUpEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.split.dragging {
            self.split.dragging = false;
            self.reveal(w);
            cx.notify();
        }
    }

    pub(super) fn workspace(&self, l: Layout, cx: &Context<Self>) -> Div {
        let body = div()
            .flex()
            .flex_1()
            .relative()
            .min_h_0()
            .overflow_hidden()
            .when(l.files && !l.overlay, |d| d.child(self.explorer(l, cx)))
            .child(self.editor(l, cx).flex_1())
            .when(l.inspect, |d| {
                d.child(self.inspection(l, cx).when(l.small, |aside| {
                    aside.absolute().right_0().top_0().occlude().shadow_lg()
                }))
            })
            .when(l.inspect && !l.small, |d| d.child(self.splitter(l, cx)))
            .when(l.files && l.overlay, |d| {
                d.child(
                    div()
                        .absolute()
                        .inset_0()
                        .occlude()
                        .bg(gpui::rgba(0x1b1b1b18))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |view, e: &gpui::MouseDownEvent, _, cx| {
                                if e.position.x > px(l.left) {
                                    view.split.files = Some(false);
                                    cx.notify();
                                }
                            }),
                        )
                        .child(self.explorer(l, cx).shadow_lg()),
                )
            });
        column()
            .size_full()
            .child(self.toolbar(l, cx))
            .child(body)
            .when(self.lost_caller, |d| {
                d.child(
                    panels::feedback(
                        "return-notice",
                        "Control unavailable. Returned to source.",
                        false,
                    )
                    .text_color(self.secondary())
                    .px(px(10.))
                    .py(px(3.)),
                )
            })
            .child(self.status_bar(l, cx))
            .on_mouse_move(cx.listener(move |view, e: &gpui::MouseMoveEvent, _, cx| {
                if view.split.dragging {
                    view.split
                        .resize(l.width, l.width - f32::from(e.position.x));
                    cx.notify();
                }
            }))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::end_drag))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::end_drag))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panes_stop_consuming_editor_width_before_they_overlap() {
        let split = Split::default();
        assert_eq!(Layout::at(&split, 1320., 743.).editor_width, 780.);
        assert_eq!(Layout::at(&split, 800., 500.).editor_width, 494.);
        assert_eq!(Layout::at(&split, 615., 389.).editor_width, 615.);
    }

    #[test]
    fn resize_is_bounded_even_after_the_window_shrinks() {
        let mut split = Split::default();
        split.resize(1440., 900.);
        assert_eq!(Layout::at(&split, 1440., 900.).right, 520.);
        assert_eq!(Layout::at(&split, 800., 500.).right, 416.);
    }
}
