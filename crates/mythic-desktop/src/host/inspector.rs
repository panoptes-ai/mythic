// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use super::*;
use workspace::{arrow, tool};

fn heading(text: &'static str) -> Div {
    div().font_weight(EMPHASIS).text_size(px(12.5)).child(text)
}

fn section(compact: bool, edge: gpui::Rgba) -> Div {
    column()
        .flex_none()
        .border_t_1()
        .border_color(edge)
        .px(px(if compact { 14. } else { 16. }))
        .py(px(if compact { 7. } else { 13. }))
        .gap(px(if compact { 4. } else { 8. }))
}

fn track(stage: usize, exit: usize, selected: bool, height: f32) -> Div {
    let stopped = stage >= exit;
    let color = if stage > exit {
        DISABLED
    } else if stopped {
        TEXT
    } else if selected {
        BLUE
    } else {
        DIM
    };
    let line = |visible, done| {
        div()
            .flex_1()
            .h(px(if done { 1. } else { 2. }))
            .when(visible, |d| d.bg(rgb(if done { DISABLED } else { DIM })))
    };
    let node = row()
        .justify_center()
        .rounded_full()
        .border_2()
        .border_color(rgb(color))
        .size(px(if stopped { 15. } else { 10. }))
        .bg(rgb(if stopped || selected { color } else { PAPER }))
        .when(stopped, |d| {
            d.child(Icon::X.draw().size(px(11.)).text_color(rgb(PAPER)))
        });
    row()
        .relative()
        .h(px(height))
        .w_full()
        .child(line(stage != 0, stage > exit))
        .child(node)
        .child(line(stage != 2, stopped))
}

fn grid() -> impl IntoElement {
    gpui::canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let mut y = px(5.);
            while y < bounds.size.height {
                let mut x = px(8.);
                while x < bounds.size.width {
                    window.paint_quad(gpui::fill(
                        Bounds::new(bounds.origin + gpui::point(x, y), size(px(1.5), px(1.5))),
                        rgb(LINE),
                    ));
                    x += px(10.);
                }
                y += px(10.);
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}

impl FoundationView {
    fn observation(&self, compact: bool, cx: &Context<Self>) -> Div {
        let (scenario, other) = match self.case() {
            Scenario::Acknowledgment => ("Acknowledgment", Scenario::Disconnect),
            Scenario::Disconnect => ("Disconnect", Scenario::Acknowledgment),
        };
        let (title, range) = match self.moment() {
            Moment::Request => ("Stop requested", "441"),
            Moment::Revoked => ("Child still running", "455–456"),
            Moment::Verified => ("Both processes exited", "464–465"),
        };
        let meta = if compact { 11. } else { 12. };
        let cite = format!("revocation.rs:{range}");
        column()
            .flex_none()
            .px(px(if compact { 14. } else { 16. }))
            .py(px(if compact { 6. } else { 13. }))
            .gap(px(if compact { 2. } else { 4. }))
            .child(
                row()
                    .gap(px(5.))
                    .text_color(self.secondary())
                    .text_size(px(meta))
                    .child(
                        button("scenario", scenario, Action::Case(other), cx)
                            .aria_label(format!("{scenario}, switch scenario"))
                            .px_0()
                            .h(px(19.))
                            .text_size(px(meta))
                            .child(Icon::Swap.draw().size(px(13.))),
                    )
                    .child("·")
                    .child(panels::checkpoint(self.moment())),
            )
            .child(
                div()
                    .id("observation")
                    .role(Role::Heading)
                    .aria_level(1)
                    .aria_label(title)
                    .font_weight(EMPHASIS)
                    .text_size(px(if compact { 17. } else { 18. }))
                    .line_height(px(22.))
                    .child(title),
            )
            .child(
                div()
                    .text_color(rgb(0x515154))
                    .text_size(px(if compact { 12. } else { 12.5 }))
                    .line_height(px(if compact { 16. } else { 18. }))
                    .child(panels::describe(self.case(), self.moment())),
            )
            .child(
                row().child(
                    button("cite", cite, Action::Follow(File::Test), cx)
                        .font_family(MONO)
                        .text_size(px(11.5))
                        .px_0()
                        .h(px(19.))
                        .child(Icon::Northeast.draw().size(px(13.))),
                ),
            )
    }

    fn replay(&self, compact: bool, cx: &Context<Self>) -> Div {
        let at = self.moment() as usize;
        let label_height = if compact { 20. } else { 28. };
        let line_height = if compact { 21. } else { 30. };
        let chart = div()
            .flex()
            .relative()
            .bg(rgb(0xfafafa))
            .text_size(px(11.5))
            .text_color(self.secondary())
            .child(grid())
            .child(
                column()
                    .flex_none()
                    .w(px(57.))
                    .pl(px(10.))
                    .pt(px(label_height))
                    .child(row().h(px(line_height)).child("Parent"))
                    .child(row().h(px(line_height)).child("Child")),
            )
            .children(Moment::ALL.into_iter().enumerate().map(|(i, m)| {
                let selected = i == at;
                let title = ["Request", "Revoked", "Verified"][i];
                column()
                    .id(("stage", i))
                    .role(Role::Button)
                    .aria_label(panels::checkpoint(m))
                    .aria_selected(selected)
                    .track_focus(&self.points[i])
                    .cursor_pointer()
                    .relative()
                    .flex_1()
                    .items_center()
                    .pb(px(if compact { 4. } else { 6. }))
                    .when(selected, |d| {
                        d.bg(gpui::rgba(0x053ffc0d))
                            .text_color(rgb(BLUE))
                            .font_weight(EMPHASIS)
                            .child(
                                div()
                                    .absolute()
                                    .left(gpui::relative(0.5))
                                    .w(px(1.))
                                    .top(px(label_height))
                                    .bottom_0()
                                    .bg(rgb(0xb8c8ff)),
                            )
                    })
                    .focus_visible(|d| d.bg(rgb(0xdce6ff)).border_b_2().border_color(rgb(BLUE)))
                    .hover(|d| d.bg(gpui::rgba(0x053ffc16)))
                    .child(row().h(px(label_height)).child(title))
                    .child(track(i, 1, selected, line_height))
                    .child(track(i, 2, selected, line_height))
                    .on_click(cx.listener(move |view, _, w, cx| view.act(Action::Moment(m), w, cx)))
            }));
        let state = |exited, name| {
            row()
                .gap(px(5.))
                .when(exited, |d| d.child(Icon::X.draw().size(px(12.))))
                .when(!exited, |d| {
                    d.child(div().size(px(7.)).rounded_full().bg(rgb(BLUE)))
                })
                .child(format!(
                    "{name} {}",
                    if exited { "exited" } else { "running" }
                ))
        };
        let step = |forward| {
            let (id, name, icon) = if forward {
                ("next", "Next checkpoint", Icon::Next)
            } else {
                ("prev", "Previous checkpoint", Icon::Prev)
            };
            let next = self.moment().step(forward);
            arrow(
                id,
                name,
                icon,
                Action::Moment(next),
                next != self.moment(),
                cx,
            )
            .h(px(if compact { 21. } else { 24. }))
            .w(px(25.))
            .rounded_none()
        };
        section(compact, self.edge())
            .child(
                row()
                    .gap(px(8.))
                    .child(heading("Process replay"))
                    .child(div().flex_1())
                    .child(
                        label(format!("{} / 3", at + 1))
                            .font_family(MONO)
                            .text_size(px(11.5)),
                    )
                    .child(
                        row()
                            .border_1()
                            .border_color(self.edge())
                            .rounded_sm()
                            .child(step(false))
                            .child(div().h_full().w(px(1.)).bg(self.edge()))
                            .child(step(true)),
                    ),
            )
            .child(
                column()
                    .rounded_sm()
                    .border_1()
                    .border_color(self.edge())
                    .overflow_hidden()
                    .child(chart)
                    .child(
                        row()
                            .justify_between()
                            .px(px(9.))
                            .py(px(if compact { 3. } else { 7. }))
                            .text_size(px(11.5))
                            .border_t_1()
                            .border_color(self.edge())
                            .child(state(at > 0, "Parent"))
                            .child(state(at > 1, "Child")),
                    ),
            )
    }

    fn preview(&self, compact: bool, cx: &Context<Self>) -> Div {
        let (icon, status, reason) = match self.moment() {
            Moment::Request => (
                Icon::Clock,
                "Stopping",
                "A request alone cannot confirm either exit.",
            ),
            Moment::Revoked if self.early => (
                Icon::Alert,
                "Stopped",
                "This would hide a child that is still running.",
            ),
            Moment::Revoked => (
                Icon::Clock,
                "Stop unconfirmed",
                "Wait for confirmation that both processes exited.",
            ),
            Moment::Verified => (
                Icon::Check,
                "Stopped",
                "Both rules agree once both exits are verified.",
            ),
        };
        let rule = |name, early| {
            button(name, name, Action::Rule(early), cx)
                .track_focus(&self.rules[usize::from(!early)])
                .aria_selected(self.early == early)
                .flex_1()
                .rounded_none()
                .text_color(self.secondary())
                .h(px(if compact { 23. } else { 26. }))
                .when(early == self.early, |d| {
                    d.font_weight(EMPHASIS)
                        .text_color(rgb(TEXT))
                        .bg(rgb(SELECTED))
                })
        };
        section(compact, self.edge())
            .child(heading("Show “Stopped” after"))
            .child(
                row()
                    .bg(rgb(BASE))
                    .border_1()
                    .border_color(self.edge())
                    .rounded_sm()
                    .overflow_hidden()
                    .child(rule("Parent exit", true))
                    .child(rule("Verified exit", false)),
            )
            .child(
                row()
                    .gap(px(5.))
                    .child(label("Status preview"))
                    .child(div().flex_1())
                    .child(icon.draw().size(px(14.)))
                    .child(
                        div()
                            .id("preview")
                            .role(Role::Status)
                            .aria_label(status)
                            .font_weight(EMPHASIS)
                            .child(status),
                    ),
            )
            .child(
                label(reason)
                    .text_size(px(if compact { 11.5 } else { 12. }))
                    .line_height(px(16.)),
            )
    }

    pub(super) fn inspection(&self, l: Layout, cx: &Context<Self>) -> Stateful<Div> {
        column()
            .id("inspector")
            .track_focus(&self.inspector)
            .role(Role::Complementary)
            .aria_label("Cancellation review")
            .flex_none()
            .w(px(l.right))
            .h_full()
            .border_l_1()
            .border_color(self.edge())
            .bg(rgb(PAPER))
            .child(
                row()
                    .h(px(l.tab))
                    .flex_none()
                    .bg(rgb(BASE))
                    .pl(px(15.))
                    .pr(px(7.))
                    .border_b_1()
                    .border_color(self.edge())
                    .gap(px(7.))
                    .child(Icon::Pulse.draw())
                    .child(heading("Inspector"))
                    .child(div().flex_1())
                    .child(
                        control(
                            "edit",
                            "Simulate or review removal of the exit check",
                            Action::Edit,
                            cx,
                        )
                        .text_color(self.secondary())
                        .text_size(px(11.5))
                        .child(Icon::Edit.draw())
                        .child(if self.edited() {
                            "Review edit"
                        } else {
                            "Simulate edit"
                        }),
                    )
                    .when(l.small, |d| {
                        d.child(tool(
                            "hide",
                            "Close inspector",
                            Icon::X,
                            Action::Inspect,
                            cx,
                        ))
                    }),
            )
            .child(
                column()
                    .id("details")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(self.observation(l.compact, cx))
                    .child(self.replay(l.compact, cx))
                    .child(self.preview(l.compact, cx)),
            )
            .child(
                row()
                    .flex_none()
                    .justify_between()
                    .px(px(14.))
                    .py(px(if l.compact { 4. } else { 7. }))
                    .border_t_1()
                    .border_color(self.edge())
                    .child(
                        button(
                            "gate",
                            "Inspect exit check",
                            Action::Go(Source {
                                file: File::Gate,
                                line: 376,
                            }),
                            cx,
                        )
                        .px_0()
                        .h(px(22.))
                        .text_color(rgb(BLUE))
                        .text_size(px(11.5))
                        .child(Icon::Northeast.draw().size(px(13.))),
                    )
                    .child(label("lib.rs:376").font_family(MONO).text_size(px(11.5))),
            )
    }
}
