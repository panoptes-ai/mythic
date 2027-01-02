// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use super::*;
use gpui::{SharedString, relative};

pub(super) const TINT: u32 = 0xedf2ff;
const GREEN: u32 = 0x007550;

pub(super) struct Ui<'a> {
    pub a: &'a State,
    pub v: &'a FoundationView,
    pub cx: &'a Context<'a, FoundationView>,
    pub narrow: bool,
    pub compact: bool,
    pub tiny: bool,
    pub height: f32,
    scroll: Option<&'a ScrollHandle>,
}

impl State {
    pub(in super::super) fn render(
        &self,
        v: &FoundationView,
        root: Stateful<Div>,
        w: &Window,
        cx: &Context<FoundationView>,
    ) -> Stateful<Div> {
        let width = f32::from(w.viewport_size().width);
        let narrow = width <= 760.;
        let ui = Ui {
            a: self,
            scroll: None,
            v,
            cx,
            narrow,
            compact: width < 925.,
            tiny: width < 550.,
            height: w.viewport_size().height.into(),
        };
        if let Some(trace) = self.trace() {
            return trace.render(&ui, root, w);
        }
        let panes = row()
            .flex_1()
            .min_h_0()
            .w_full()
            .items_stretch()
            .when(!narrow || !self.detail, |d| {
                d.child(ui.scrolled(&self.canvas).map())
            })
            .when(!narrow || self.detail, |d| d.child(ui.inspector()));
        let main = column()
            .id("dispatch")
            .size_full()
            .child(ui.toolbar())
            .child(panes)
            .child(ui.footer())
            .when(self.dialog.is_some(), |d| {
                d.role(Role::Group)
                    .a11y_synthetic_children(|t| t.parent_node().set_hidden())
            });
        root.aria_label("Mythic · Dispatch architecture")
            .child(main)
            .when_some(self.dialog, |d, dialog| {
                d.child(ui.scrolled(&self.sheet).dialog(dialog))
            })
    }
}

pub(super) fn symbol(icon: Icon) -> gpui::Svg {
    icon.draw().text_color(rgb(TEXT))
}
pub(super) fn bold(s: impl Into<SharedString>) -> Div {
    div().font_weight(EMPHASIS).child(s.into())
}
// GPUI text children are painted without creating independent accessibility
// nodes. Give non-interactive prose a value as well as a visible label.
pub(super) fn prose(id: &'static str, text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    div()
        .id(id)
        .role(Role::Label)
        .aria_value(text.clone())
        .child(text)
}

pub(super) fn surface() -> Div {
    column()
        .border_1()
        .border_color(rgb(0xd6dae3))
        .rounded_md()
        .bg(rgb(PAPER))
        .p(px(10.))
        .gap(px(6.))
        .flex_none()
}

impl<'a> Ui<'a> {
    pub(super) fn scrolled(&self, scroll: &'a ScrollHandle) -> Self {
        Self {
            scroll: Some(scroll),
            ..*self
        }
    }

    pub(super) fn button(
        &self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        cmd: impl Into<Option<Cmd>>,
    ) -> Stateful<Div> {
        let name = name.into();
        let dialog = self.a.dialog;
        let inspected = self.a.map.inspection();
        let cmd = cmd.into();
        // Keep the last route generation even on return to the same
        // architecture record, so delayed map clicks cannot cross the visit.
        let link_view = self.a.links.as_ref().map(|trace| trace.links.inspection());
        let neutral = self.a.trace().is_some() || matches!(cmd, Some(Cmd::Decisions));
        let base = row()
            .id(id)
            .role(Role::Button)
            .flex_none()
            .rounded_md()
            .border_1()
            .border_color(gpui::transparent_black())
            .px(px(7.))
            .gap(px(6.))
            .h(px(27.))
            .justify_center()
            .whitespace_nowrap();
        let Some(cmd) = cmd else {
            return base
                .aria_label(format!("{name}, unavailable"))
                .text_color(self.v.secondary())
                .a11y_synthetic_children(|t| t.parent_node().set_disabled());
        };
        // Tab moves focus without scrolling in GPUI. Measure only controls
        // in overflowing panes and reveal on keyboard traversal, never on paint.
        let base = if let Some(scroll) = self.scroll.filter(|s| s.max_offset().y > px(0.)) {
            let bounds = Rc::new(Cell::new(Bounds::default()));
            let target = bounds.clone();
            let pane = scroll.clone();
            base.relative()
                .child(
                    gpui::canvas(move |b, _, _| target.set(b), |_, _, _, _| {})
                        .absolute()
                        .inset_0(),
                )
                .on_action(move |_: &RevealControl, w, _| {
                    let control: Bounds<gpui::Pixels> = bounds.get();
                    let visible = pane.bounds();
                    let delta = (visible.top() + px(3.) - control.top()).max(px(0.))
                        + (visible.bottom() - px(3.) - control.bottom()).min(px(0.));
                    if delta != px(0.) {
                        pane.set_offset(pane.offset() + gpui::point(px(0.), delta));
                        w.refresh();
                    }
                })
        } else {
            base
        };
        base.aria_label(name)
            .focusable()
            .tab_stop(true)
            .cursor_pointer()
            .hover(move |d| {
                d.bg(rgb(if neutral { HOVER } else { 0xe3e7f0 }))
                    .text_color(rgb(TEXT))
            })
            .active(move |d| d.bg(rgb(if neutral { SELECTED } else { 0xd5dff6 })))
            .focus_visible(move |d| {
                if neutral {
                    return d.border_color(rgb(TEXT));
                }
                d.border_color(rgb(BLUE))
                    .bg(rgb(0xe1eaff))
                    .text_color(rgb(TEXT))
            })
            .on_click(self.cx.listener(move |v, _, w, cx| {
                if v.architecture.as_ref().is_some_and(|a| {
                    a.dialog == dialog
                        && a.map.is_current(&inspected)
                        && match (&a.links, &link_view) {
                            (Some(trace), Some(token)) => trace.links.is_current(token),
                            (None, None) => true,
                            _ => false,
                        }
                }) {
                    v.command(cmd, w, cx)
                }
            }))
    }

    pub(super) fn action(
        &self,
        id: &'static str,
        name: impl Into<SharedString>,
        cmd: impl Into<Option<Cmd>>,
        primary: bool,
    ) -> Stateful<Div> {
        let name = name.into();
        let cmd = cmd.into();
        self.button(id, name.clone(), cmd)
            .child(name)
            .bg(rgb(PAPER))
            .border_color(self.v.edge())
            .when(primary && cmd.is_some(), |d| {
                d.bg(rgb(BLUE)).text_color(rgb(PAPER)).font_weight(EMPHASIS)
            })
            .when(cmd.is_none(), |d| d.bg(rgb(0xededf0)))
    }

    fn toolbar(&self) -> Div {
        let a = self.a;
        let mut bar = row()
            .h(px(44.))
            .flex_none()
            .px(px(if self.tiny { 5. } else { 15. }))
            .gap(px(3.))
            .justify_between()
            .border_b_1()
            .border_color(self.v.edge())
            .bg(rgb(0xfcfcfd));
        let brand = row()
            .gap(px(12.))
            .child(icons::wordmark())
            .when(!self.tiny, |d| {
                d.child(div().w(px(1.)).h(px(18.)).bg(self.v.edge()))
                    .child(bold("Dispatch"))
                    .when(!self.compact, |d| {
                        d.child(label("/")).child(label("Architecture"))
                    })
            });
        let mut tools = row().gap(px(3.));
        for (forward, id, name, ic) in [
            (false, "back", "Back", Icon::Left),
            (true, "forward", "Forward", Icon::Right),
        ] {
            let enabled = a.map.can_travel(forward);
            tools = tools.child(
                self.button(id, name, enabled.then_some(Cmd::Travel(forward)))
                    .px(px(4.))
                    .child(
                        ic.draw()
                            .text_color(rgb(if enabled { TEXT } else { DISABLED })),
                    ),
            );
        }
        tools = tools.child(
            self.button(
                "find",
                "Search the map and files",
                Cmd::Open(Dialog::Search),
            )
            .bg(rgb(0xededef))
            .border_color(self.v.edge())
            .child(symbol(Icon::Search))
            .when(!self.tiny, |d| {
                d.w(px(if self.compact { 142. } else { 290. }))
                    .child(label("Search").flex_1())
                    .child(
                        label(if cfg!(target_os = "macos") {
                            "⌘ K"
                        } else {
                            "Ctrl K"
                        })
                        .text_size(px(11.)),
                    )
            }),
        );
        bar = bar.child(brand).child(tools).child(
            self.button("changes", "Try a change", Cmd::Open(Dialog::Changes))
                .when(!self.tiny, |d| d.child(symbol(Icon::Refresh)))
                .child("Try a change")
                .child(symbol(Icon::Down)),
        );
        bar
    }

    fn footer(&self) -> Div {
        let a = self.a;
        let message = if a.map.checking() {
            "Checking for changes…"
        } else {
            match a.map.files() {
                Files::Denied => "Access denied",
                Files::Renamed => "Missing file",
                _ if a.map.contains(Item::Incoming) => "New suggestion",
                _ => "Sample project · 06bc9f5",
            }
        };
        row()
            .h(px(28.))
            .flex_none()
            .px(px(12.))
            .gap(px(8.))
            .border_t_1()
            .border_color(self.v.edge())
            .bg(rgb(BASE))
            .child(
                panels::feedback("map-status", format!("Preview  ·  {message}"), false)
                    .flex_1()
                    .truncate(),
            )
            .when(!self.tiny, |d| d.child(label("Switch pane  F6")))
            .child(
                self.button("keys", "Keyboard shortcuts", Cmd::Open(Dialog::Keys))
                    .child(symbol(Icon::Keyboard))
                    .when(!self.tiny, |d| d.child("Shortcuts")),
            )
    }

    fn node(&self, item: Item, name: &'static str, subtitle: &'static str) -> Stateful<Div> {
        let selected = self.a.map.selected() == item;
        self.button(
            name,
            format!("{name} · {subtitle} · {}", version(item)),
            Cmd::Show(item),
        )
        .flex_col()
        .items_start()
        .gap(px(3.))
        .flex_1()
        .min_w_0()
        .max_w(px(234.))
        .h(px(if self.compact { 82. } else { 103. }))
        .px(px(if self.compact { 8. } else { 15. }))
        .border_color(rgb(0xc7cede))
        .rounded_lg()
        .bg(rgb(PAPER))
        .shadow_sm()
        .aria_toggled(selected.into())
        .when(selected, |d| {
            d.bg(rgb(0xf4f7ff))
                .border_color(rgb(BLUE))
                .text_color(rgb(BLUE))
        })
        .child(
            icon(item)
                .draw()
                .size(px(18.))
                .text_color(rgb(if selected { BLUE } else { TEXT })),
        )
        .child(
            bold(name)
                .text_size(px(if self.compact { 14. } else { 16. }))
                .mt(px(4.)),
        )
        .child(
            div()
                .text_size(px(if self.compact { 11. } else { 12. }))
                .text_color(if selected {
                    rgb(BLUE)
                } else {
                    self.v.secondary()
                })
                .child(subtitle),
        )
    }

    fn diagram(&self) -> Div {
        let map = &self.a.map;
        let pins = if map.pins().is_empty() {
            "Pin items…".to_owned()
        } else {
            format!("Pinned ({})", map.pins().len())
        };
        let boundary = |item: Item, name: &'static str, kind: &'static str| {
            self.button(name, format!("{name} · {kind}"), Cmd::Show(item))
                .child(symbol(icon(item)))
                .child(bold(name))
                .aria_toggled((map.selected() == item).into())
                .when(!self.compact, |d| d.child(label(kind)))
        };
        let arrow = self
            .button(
                "transfer",
                "One job reached Spool · Test event 7",
                Cmd::Show(Item::Transfer),
            )
            .flex_col()
            .h(px(66.))
            .px_0()
            .gap(px(1.))
            .text_color(self.v.secondary())
            .text_size(px(11.))
            .w(relative(if self.compact { 0.20 } else { 0.26 }))
            .child("1 job")
            .child(
                row()
                    .w_full()
                    .child(div().h(px(1.)).bg(self.v.secondary()).flex_1())
                    .child(symbol(Icon::Next).ml(px(-9.))),
            )
            .child(symbol(Icon::Pulse));
        let application = column()
            .rounded_lg()
            .bg(rgb(PAPER))
            .border_dashed()
            .border_1()
            .border_color(rgb(0xa9b1c6))
            .px(px(if self.compact { 9. } else { 27. }))
            .pt(px(9.))
            .pb(px(if self.compact { 12. } else { 34. }))
            .gap(px(if self.compact { 9. } else { 21. }))
            .child(
                row()
                    .justify_between()
                    .child(boundary(Item::Relay, "Relay", "Application"))
                    .child(
                        self.button("expiry", "When do jobs expire?", Cmd::Show(Item::Expiry))
                            .text_color(rgb(BLUE))
                            .child(if self.tiny {
                                "When jobs expire"
                            } else {
                                "When do jobs expire?"
                            })
                            .child(Icon::Next.draw()),
                    ),
            )
            .child(
                row()
                    .justify_center()
                    .child(self.node(Item::Gateway, "Gateway", "Sends jobs"))
                    .child(arrow)
                    .child(self.node(Item::Review, "Spool", "Stores jobs")),
            );
        column()
            .mt(px(20.))
            .rounded_lg()
            .bg(rgb(0xf8f9fc))
            .border_1()
            .border_color(self.v.edge())
            .px(px(if self.compact { 10. } else { 34. }))
            .pt(px(10.))
            .pb(px(if self.compact { 14. } else { 36. }))
            .gap(px(9.))
            .child(
                row()
                    .justify_between()
                    .child(boundary(Item::Dispatch, "Dispatch", "System"))
                    .child(
                        self.button("group", pins.clone(), Cmd::Open(Dialog::Pins))
                            .child(symbol(Icon::Pin))
                            .child(pins),
                    ),
            )
            .child(application)
    }

    pub(super) fn badge(&self, item: Item) -> Div {
        let state = self.a.map.status(item);
        let (ic, color) = match state {
            Status::Chosen | Status::Accepted => (Icon::Check, rgb(GREEN)),
            Status::Replaced => (Icon::Clock, self.v.secondary()),
            _ => (Icon::Circle, rgb(TEXT)),
        };
        row()
            .gap(px(4.))
            .text_color(color)
            .child(ic.draw().size(px(13.)).text_color(color))
            .child(status(state))
    }

    fn answer(&self, i: Item, handle: &FocusHandle) -> Stateful<Div> {
        let a = self.a;
        let selected = a.map.selected() == i;
        let who = a.who(i);
        let reason = a.explanation(i);
        let name = if a.map.note(i).is_some() {
            format!("{who} · {reason} · {}", status(a.map.status(i)))
        } else {
            format!(
                "{who} · {reason} · {} · {}",
                status(a.map.status(i)),
                version(i)
            )
        };
        let summary = || {
            div()
                .text_color(self.v.secondary())
                .truncate()
                .child(reason.clone())
        };
        let mut line = row()
            .gap(px(9.))
            .w_full()
            .child(
                icon(i)
                    .draw()
                    .text_color(rgb(if selected { BLUE } else { TEXT })),
            )
            .child(
                column()
                    .gap(px(3.))
                    .flex_1()
                    .min_w_0()
                    .child(bold(who).text_size(px(14.)))
                    .when(!self.compact, |d| d.child(summary())),
            )
            .child(self.badge(i));
        if !self.compact {
            line = line.child(symbol(Icon::Next).size(px(12.)))
        }
        self.button(format!("answer-{}", version(i)), name, Cmd::Show(i))
            .track_focus(handle)
            .aria_toggled(selected.into())
            .h(px(56.))
            .px(px(10.))
            .flex_col()
            .gap(px(3.))
            .items_start()
            .w_full()
            .when(selected, |d| d.bg(rgb(TINT)).text_color(rgb(0x0738bd)))
            .child(line)
            .when(self.compact, |d| d.child(summary().ml(px(24.))))
    }

    fn map(&self) -> Stateful<Div> {
        let a = self.a;
        let map = &a.map;
        let pad = px(if self.tiny { 15. } else { 30. });
        let mut intro = column().flex_none().pt(pad).child(
            bold("Where do jobs wait?")
                .id("concern")
                .role(Role::Heading)
                .aria_label("Where do jobs wait?")
                .text_size(px(if self.tiny { 21. } else { 25. }))
                .line_height(px(32.)),
        );
        if map.active() == Item::Review {
            intro = intro.child(
                prose("answer", "Gateway sends each job to the queue in Spool.")
                    .mt(px(6.))
                    .text_size(px(13.))
                    .text_color(self.v.secondary()),
            );
        } else {
            intro = intro.child(
                row()
                    .gap(px(6.))
                    .child(
                        prose(
                            "choice",
                            format!(
                                "You chose {}. The diagram still shows the original review.",
                                a.who(map.active())
                            ),
                        )
                        .flex_1(),
                    )
                    .child(
                        self.button("undo", "Undo choice", Cmd::Undo)
                            .text_color(rgb(BLUE))
                            .child("Undo"),
                    ),
            );
        }
        if map.files() != Files::Original {
            let text = if map.files() == Files::Denied {
                "You no longer have access to the code."
            } else {
                "We can’t find queue.h at its original location."
            };
            intro = intro.child(self.notice(text, Item::Include, "See affected files"));
        }
        if map.contains(Item::Incoming)
            && map.selected() != Item::Incoming
            && map.status(Item::Incoming) == Status::Suggested
        {
            intro = intro.child(self.notice(
                "An agent thinks Gateway might keep a copy.",
                Item::Incoming,
                "See why",
            ));
        }
        intro = intro.child(self.diagram()).child(
            row()
                .mt(px(21.))
                .pb(px(6.))
                .mb(px(5.))
                .justify_between()
                .border_b_1()
                .border_color(self.v.edge())
                .child(bold("How we got here").text_size(px(14.)))
                .child(
                    self.button("code", "View code", Cmd::Show(Item::Include))
                        .child(Icon::Code.draw())
                        .text_color(rgb(BLUE))
                        .child("View code"),
                ),
        );
        let mut canvas = column()
            .id("map")
            .role(Role::Group)
            .aria_label("Dispatch map")
            .flex_1()
            .min_w_0()
            .px(pad)
            .pb(px(30.))
            .overflow_y_scroll()
            .track_scroll(&a.canvas)
            .child(intro)
            .children(a.answers.iter().map(|(i, h)| self.answer(*i, h)));
        if !map.pins().is_empty() {
            let title = if map.name().is_empty() {
                "Pinned"
            } else {
                map.name()
            };
            canvas = canvas.child(
                row()
                    .mt(px(20.))
                    .border_t_1()
                    .border_color(self.v.edge())
                    .py(px(6.))
                    .flex_none()
                    .child(symbol(Icon::Pin))
                    .child(
                        prose("pin-name", title.to_owned())
                            .font_weight(EMPHASIS)
                            .ml(px(6.))
                            .flex_1()
                            .truncate(),
                    )
                    .child(
                        self.button("rename", "Rename pinned items", Cmd::Open(Dialog::Rename))
                            .child("Rename…"),
                    )
                    .child(
                        self.button("edit-pins", "Edit pinned items", Cmd::Open(Dialog::Pins))
                            .child("Edit…"),
                    ),
            );
            if map.pins().iter().any(|&i| map.unresolved(i)) {
                canvas = canvas.child(panels::feedback(
                    "missing-pin",
                    "A file is unavailable. Your pins are still here.",
                    true,
                ));
            }
            canvas = canvas.children(map.pins().iter().map(|&i| self.jump("pin", i)));
        }
        canvas
    }

    fn notice(&self, text: &'static str, item: Item, action: &'static str) -> Div {
        column()
            .mt(px(10.))
            .rounded_md()
            .p(px(8.))
            .bg(rgb(TINT))
            .items_start()
            .child(prose(action, text))
            .child(
                self.button(action, action, Cmd::Show(item))
                    .child(action)
                    .text_color(rgb(BLUE))
                    .child(Icon::Next.draw()),
            )
    }
}
