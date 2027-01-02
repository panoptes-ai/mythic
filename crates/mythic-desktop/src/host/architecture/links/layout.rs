// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use super::*;

impl Trace {
    pub(in super::super) fn render(
        &self,
        ui: &Ui<'_>,
        root: Stateful<Div>,
        w: &Window,
    ) -> Stateful<Div> {
        let root = root
            .aria_label("Mythic · Dispatch · Changes")
            .capture_key_down(ui.cx.listener(FoundationView::capture_links));
        let brand = row()
            .gap(px(6.))
            .child(Icon::Layers.draw())
            .child(bold("Dispatch"));
        let bar = row()
            .flex_none()
            .border_b_1()
            .border_color(rgb(LINE))
            .h(px(36.))
            .px(px(9.))
            .gap(px(4.))
            .child(brand)
            .child(div().w(px(1.)).mx(px(5.)).h(px(16.)).bg(rgb(LINE)));
        let Some(data) = self.links.sample() else {
            let checking = self.links.checking();
            let retry = if checking {
                "Checking…"
            } else {
                "Check access"
            };
            let heading = if checking {
                "Checking access…"
            } else {
                "Access denied"
            };
            let hint = "Changes and pins are hidden until you regain access to this project.";
            return root
                .child(bar.child(prose("safe-crumb", "Architecture  /  Changes")))
                .child(
                    column()
                        .flex_1()
                        .justify_center()
                        .items_center()
                        .gap(px(10.))
                        .p(px(18.))
                        .child(symbol(Icon::Lock).size(px(24.)))
                        .child(
                            prose("access-status", heading)
                                .role(Role::Status)
                                .aria_label(heading)
                                .font_weight(EMPHASIS)
                                .text_size(px(17.)),
                        )
                        .when(!checking, |d| {
                            d.child(
                                prose("access-help", hint)
                                    .max_w(px(290.))
                                    .text_center()
                                    .text_color(rgb(DIM)),
                            )
                        })
                        .child(
                            ui.button(
                                "retry-access",
                                retry,
                                (!checking).then_some(Cmd::Link(Act::Check)),
                            )
                            .track_focus(&self.retry)
                            .border_color(ui.v.edge())
                            .child(icon(Icon::Refresh))
                            .child(retry),
                        ),
                );
        };
        let p = Page {
            ui,
            trace: self,
            data,
            window: w,
        };
        if let Some(review) = self.comparison() {
            return p.comparison(root, review);
        }
        let bar = bar
            .when(!ui.tiny, |b| {
                b.child(
                    ui.button(
                        "architecture-return",
                        "Return to architecture",
                        Cmd::Link(Act::Exit),
                    )
                    .child("Architecture"),
                )
                .child(div().w(px(1.)).h(px(16.)).bg(rgb(LINE)))
            })
            .child(
                p.menu(
                    Menu::Changes,
                    ui.button(
                        "choose-change",
                        "Changes",
                        Cmd::Link(Act::Menu(Menu::Changes)),
                    )
                    .child("Changes")
                    .child(icon(Icon::Down)),
                ),
            )
            .child(
                ui.button(
                    "compare-evidence",
                    "Compare evidence",
                    Cmd::Link(Act::Compare(Action::Enter)),
                )
                .track_focus(&self.compare)
                .child("Compare"),
            )
            .child(div().flex_1())
            .child(p.ghost(
                "link-back",
                "Back (Alt ←)",
                Act::Travel(false),
                Icon::Left,
                true,
            ))
            .child(p.ghost(
                "link-forward",
                "Forward (Alt →)",
                Act::Travel(true),
                Icon::Right,
                !self.forward.is_empty(),
            ))
            .child(p.menu(
                Menu::Cases,
                p.ghost(
                    "sample-cases",
                    "Try a change",
                    Act::Menu(Menu::Cases),
                    Icon::Swap,
                    true,
                ),
            ));
        let panes = row()
            .flex_1()
            .min_h_0()
            .items_stretch()
            .when(!narrow(w) || !self.detail, |d| d.child(p.list()))
            .when(!narrow(w) || self.detail, |d| d.child(p.inspector()));
        let pins = format!("Pins ({})", data.pins().len());
        let footer = row()
            .flex_none()
            .h(px(26.))
            .border_t_1()
            .border_color(rgb(LINE))
            .bg(rgb(BASE))
            .text_color(rgb(DIM))
            .text_size(px(11.))
            .px(px(8.))
            .gap(px(7.))
            .child(
                prose("sample-status", self.notice)
                    .role(Role::Status)
                    .aria_label(self.notice)
                    .flex_1()
                    .truncate(),
            )
            .child(
                p.menu(
                    Menu::Pins,
                    ui.button("link-pins", pins.clone(), Cmd::Link(Act::Menu(Menu::Pins)))
                        .child(pins),
                ),
            )
            .when(!ui.tiny, |d| d.child("Switch pane   F6"))
            .child(p.menu(
                Menu::Keys,
                p.ghost(
                    "link-shortcuts",
                    "Keyboard shortcuts",
                    Act::Menu(Menu::Keys),
                    Icon::Keyboard,
                    true,
                ),
            ));
        root.child(bar).child(panes).child(footer)
    }
}

pub(super) fn status(decision: Decision) -> Div {
    let (name, color, i) = match decision.statement().adoption {
        Adoption::Explicit => ("Explicit", 0x007550, Icon::Check),
        Adoption::Delegated { .. } => ("Delegated", 0x007550, Icon::Check),
        Adoption::Proposed => ("Proposed", 0x965200, Icon::Circle),
        Adoption::Superseded { .. } => ("Superseded", DIM, Icon::Clock),
    };
    row()
        .flex_none()
        .text_size(px(11.))
        .gap(px(4.))
        .text_color(rgb(color))
        .child(icon(i).size(px(11.)).text_color(rgb(color)))
        .child(name)
}

pub(super) fn state(decision: Decision) -> &'static str {
    match decision.statement().adoption {
        Adoption::Explicit => "explicit",
        Adoption::Delegated { .. } => "delegated",
        Adoption::Proposed => "proposed",
        Adoption::Superseded { .. } => "superseded",
    }
}

impl Page<'_> {
    fn list(&self) -> Stateful<Div> {
        let t = self.trace;
        let selected = self.data.selected();
        let c = selected.change();
        let ui = self.ui.scrolled(&t.left);
        let (question, why) = match c.expected() {
            Some(model::links::Behavior::KeepDeadline) => (
                "Why keep the first deadline?",
                "Restarting the clock on every retry could keep an undelivered job in the queue forever.",
            ),
            Some(model::links::Behavior::CommonCutoff) => (
                "Why show a deadline?",
                "Each worker needs to see the same cutoff, even after a retry.",
            ),
            None => (
                "Why rename the helper?",
                "No decision is linked to this change. The name alone can’t tell us why it changed.",
            ),
        };
        let compact =
            self.window.viewport_size().width < px(838.) && !narrow(self.window) || self.ui.tiny;
        let mut list = column()
            .id("change-list")
            .role(Role::Group)
            .aria_label("Change and decisions")
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .track_scroll(&t.left)
            .px(px(15.))
            .pb(px(14.))
            .child(
                column()
                    .flex_none()
                    .child(
                        row()
                            .h(px(31.))
                            .flex_none()
                            .gap(px(6.))
                            .text_color(rgb(DIM))
                            .border_b_1()
                            .border_color(rgb(LINE))
                            .child(icon(Icon::Branch))
                            .child(
                                prose("change-name", format!("{} · {}", c.title(), c.record()))
                                    .text_size(px(11.))
                                    .truncate(),
                            ),
                    )
                    .child(
                        prose("why", question)
                            .font_weight(FontWeight::BOLD)
                            .text_size(px(18.))
                            .line_height(px(24.))
                            .mt(px(10.))
                            .flex_none(),
                    )
                    .child(prose("why-answer", why).mt(px(3.)).mb(px(10.)).flex_none())
                    .when(c == ProductChange::Retry, |d| d.child(self.example(&ui)))
                    .child(
                        row()
                            .mt(px(6.))
                            .h(px(30.))
                            .flex_none()
                            .border_b_1()
                            .border_color(rgb(LINE))
                            .child(bold("Decisions").flex_1())
                            .child(
                                ui.button("go-policy", "Relay and Spool", Cmd::Link(Act::Policy))
                                    .child(icon(Icon::Apps))
                                    .child("Relay and Spool")
                                    .child(icon(Icon::Next)),
                            ),
                    ),
            );
        if selected == Selection::Unknown {
            return list
                .child(prose("unknown", "Rationale unknown").my(px(12.)))
                .child(
                    ui.button(
                        "browse-changes",
                        "Browse other changes",
                        Cmd::Link(Act::Menu(Menu::Changes)),
                    )
                    .track_focus(&t.selected)
                    .border_color(rgb(LINE))
                    .child("Browse other changes"),
                );
        }
        for l in c.links() {
            let decision = l.decision();
            let s = decision.statement();
            let note = match decision {
                Decision::First => "Retries must count toward the same time limit.",
                Decision::Utc => "Workers may run in different time zones.",
                Decision::Day => "The review names Relay but gives no reason for one day.",
                Decision::Week => "A competing suggestion gives offline workers more time.",
                Decision::Restart => "",
            };
            if decision == Decision::Restart {
                list = list.child(
                    bold("History")
                        .mt(px(11.))
                        .pb(px(4.))
                        .border_b_1()
                        .border_color(rgb(LINE)),
                );
            }
            let chosen = selected.link() == Some(l);
            let text = column()
                .flex_1()
                .min_w_0()
                .child(bold(s.title).whitespace_normal())
                .when(!note.is_empty(), |d| {
                    d.child(small(note).whitespace_normal())
                })
                .when(compact, |d| {
                    d.child(
                        row()
                            .gap(px(9.))
                            .child(small(s.record.to_string()))
                            .child(status(decision)),
                    )
                });
            list = list.child(
                ui.button(
                    ("decision", usize::from(l.original().0)),
                    format!("{}, {}, {}. {note}", s.title, s.record, state(decision)),
                    Cmd::Link(Act::Show(Selection::Linked(l))),
                )
                .aria_toggled(chosen.into())
                .h_auto()
                .min_h(px(32.))
                .py(px(4.))
                .rounded_sm()
                .relative()
                .when(chosen, |b| {
                    b.track_focus(&t.selected).bg(rgb(SELECTED)).child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .bottom_0()
                            .w(px(2.))
                            .bg(rgb(TEXT)),
                    )
                })
                .child(icon(if note.is_empty() {
                    Icon::Clock
                } else {
                    Icon::Branch
                }))
                .child(text)
                .when(!compact, |b| {
                    b.child(small(s.record.to_string()))
                        .child(status(decision).w(px(90.)))
                }),
            );
        }
        list
    }

    fn example(&self, ui: &Ui<'_>) -> Stateful<Div> {
        let bar = |before| {
            let color = if before { 0xaaaaaa } else { BLUE };
            row()
                .h(px(20.))
                .child(small(if before { "Before" } else { "After" }).w(px(49.)))
                .child(
                    div().flex_1().mr(px(41.)).child(
                        div()
                            .relative()
                            .w(gpui::relative(if before { 1. } else { 60. / 105. }))
                            .h(px(4.))
                            .rounded_md()
                            .bg(rgb(color))
                            .child(
                                bold(if before { "10:45" } else { "10:00" })
                                    .absolute()
                                    .left_full()
                                    .w(px(40.))
                                    .whitespace_nowrap()
                                    .ml(px(5.))
                                    .top(px(-7.))
                                    .text_size(px(11.)),
                            ),
                    ),
                )
        };
        let expanded = self.trace.open.contains(&Section::Example);
        let explanation = "At 09:45, a job queued at 09:00 has 15 minutes left. The old rule gave it another hour. The one-hour limit is illustrative.";
        let axis = row()
            .ml(px(49.))
            .mr(px(41.))
            .child(small("Queued 9:00").w(gpui::relative(45. / 105.)))
            .child(small("Retry 9:45"));
        let marker = div()
            .absolute()
            .left(px(49.))
            .right(px(41.))
            .top(px(16.))
            .bottom_0()
            .child(
                div()
                    .relative()
                    .left(gpui::relative(45. / 105.))
                    .w(px(1.))
                    .h_full()
                    .bg(rgb(0x929292)),
            );
        let show = self
            .toggle(
                ui,
                "example",
                "45 minutes less in the queue",
                Section::Example,
            )
            .px_0()
            .child(icon(Icon::Clock))
            .child("45 minutes less in the queue")
            .child(icon(if expanded { Icon::Down } else { Icon::Next }));
        let description = "Expected, untested. Queued at 9:00, retried at 9:45. Before, expires at 10:45. After, expires at 10:00.";
        let title = row()
            .flex_wrap()
            .justify_between()
            .gap(px(6.))
            .child(bold("What changes for a waiting job?"))
            .child(small("Example · 1-hour limit"));
        let untested = "Event 7 confirms a transfer only. No test measured expiry.";
        column()
            .id("deadline-example")
            .role(Role::Group)
            .aria_label(description)
            .border_y_1()
            .border_color(rgb(LINE))
            .py(px(6.))
            .flex_none()
            .gap(px(2.))
            .child(title)
            .child(
                column()
                    .relative()
                    .child(axis)
                    .child(bar(true))
                    .child(bar(false))
                    .child(marker),
            )
            .child(
                row()
                    .flex_wrap()
                    .justify_between()
                    .gap(px(6.))
                    .child(show)
                    .child(small("Expected · untested")),
            )
            .when(expanded, |d| {
                d.child(prose("expected", explanation))
                    .child(prose("no-measurement", untested).text_color(rgb(DIM)))
            })
    }
}
