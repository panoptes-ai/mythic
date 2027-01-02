// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use super::*;
use view::{Ui, bold, prose, surface, symbol};

impl Ui<'_> {
    pub(super) fn jump(&self, group: &'static str, i: Item) -> Stateful<Div> {
        let title = self.a.title(i);
        let by = format!("{} · {}", source(i), version(i));
        self.button(
            format!("{group}-{}", version(i)),
            format!("{title} · {by}"),
            Cmd::Show(i),
        )
        .h(px(47.))
        .w_full()
        .justify_start()
        .gap(px(8.))
        .child(symbol(icon(i)))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(div().truncate().child(title))
                .child(label(by).truncate().text_size(px(11.))),
        )
        .child(symbol(Icon::Next).size(px(12.)))
    }

    fn entry(&self, i: Item) -> Stateful<Div> {
        let (name, hint) = entry(i);
        self.button(
            format!("related-{}", version(i)),
            format!("{name} · {hint} · {}", version(i)),
            Cmd::Show(i),
        )
        .w_full()
        .h(px(31.))
        .child(symbol(icon(i)))
        .child(div().flex_1().truncate().child(name))
        .child(label(hint).text_size(px(11.)))
        .child(symbol(Icon::Next).size(px(12.)))
    }

    fn section(&self, name: &'static str, open: bool, cmd: Cmd) -> Stateful<Div> {
        self.button(name, name, cmd)
            .w_full()
            .justify_start()
            .h(px(31.))
            .aria_expanded(open)
            .child(symbol(if open { Icon::Down } else { Icon::Next }).size(px(12.)))
            .child(bold(name))
    }

    fn code(&self) -> Div {
        let a = self.a;
        let restore = |text| {
            self.action(
                "restore",
                text,
                Cmd::Change(Change::Files(Files::Original)),
                false,
            )
        };
        let mut block = column().flex_none().gap(px(8.)).p(px(7.));
        let Some(code) = a.map.excerpts() else {
            return if a.map.checking() {
                block.child("Checking for changes…")
            } else {
                block
                    .child(panels::feedback(
                        "denied",
                        "You can’t view these files or their earlier versions.",
                        true,
                    ))
                    .child(restore("Restore access in preview"))
            };
        };
        if code.historical {
            let message = "We can’t find north/queue.h. The file at north/jobs.h might be a different file. You’re looking at the last saved copy of queue.h.";
            block = block.child(panels::feedback("missing", message, true));
        }
        for (path, id, text) in [
            ("north/main.c", "10 · r1", code.main),
            ("north/queue.h", "11 · r1", code.header),
        ] {
            let mut sheet = surface()
                .id(path)
                .role(Role::Group)
                .aria_label(format!("{path} · {id} · {text}"))
                .child(
                    row()
                        .gap(px(6.))
                        .child(Icon::Code.draw())
                        .child(bold(path).flex_1())
                        .child(label(id).font_family(MONO)),
                );
            for (n, line) in text.lines().enumerate() {
                sheet = sheet.child(
                    row()
                        .font_family(MONO)
                        .gap(px(8.))
                        .child(label((n + 1).to_string()))
                        .child(
                            div()
                                .when(n > 0 || code.header == text, |d| d.bg(rgb(0xffefb5)))
                                .child(line),
                        ),
                );
            }
            block = block.child(sheet);
        }
        block = block
            .child(self.section("How the scan matched these files", a.expanded, Cmd::Expand))
            .when(a.expanded, |d| {
                d.child(prose("spans", "UTF-8 bytes [6, 24) and [0, 20)"))
                    .child(prose("rule", "c/sibling-include/v1 · Low confidence"))
            });
        block.when(code.historical, |d| {
            d.child(restore("Restore queue.h in preview"))
        })
    }

    fn support(&self, i: Item) -> Div {
        let a = self.a;
        let mut block = column().flex_none();
        if let Some((file, id, text)) = i.document() {
            let hint = match i.basis() {
                Basis::Observation => "Test event",
                Basis::Alternative => "Agent note",
                _ => "Review",
            };
            block = block
                .child(
                    self.button(
                        "document",
                        format!("{file} · {hint} · {id} · r1"),
                        Cmd::Expand,
                    )
                    .aria_expanded(a.expanded)
                    .h(px(31.))
                    .child(symbol(Icon::Sheet))
                    .child(div().flex_1().child(file))
                    .child(label(hint).text_size(px(11.)))
                    .child(symbol(if a.expanded { Icon::Down } else { Icon::Next }).size(px(12.))),
                )
                .when(a.expanded, |d| {
                    d.child(
                        surface()
                            .child(label(format!("{id} · r1")).font_family(MONO))
                            .child(prose("statement", text.trim_end())),
                    )
                });
        } else if let Some(note) = a.map.note(i) {
            block = block.child(surface().child(prose("reason", note.reason.to_string())));
            if note.target != Item::Review {
                block = block.child(self.jump("target", note.target));
            }
        } else if i.basis() == Basis::Inference {
            block = block.child(self.code());
        } else {
            block = block.child(
                prose(
                    "no-proof",
                    "The agent didn’t include a test or a link to the code.",
                )
                .p(px(8.)),
            );
        }
        block.children(evidence(i).iter().map(|&target| self.entry(target)))
    }

    fn summary(&self, i: Item) -> Div {
        let a = self.a;
        let map = &a.map;
        let title = if i == Item::Review {
            "Why Spool?"
        } else {
            a.title(i)
        };
        let meta = |key: &'static str, value: Div| {
            row()
                .gap(px(10.))
                .child(label(key).w(px(46.)).text_right())
                .child(value)
        };
        let mut summary = column()
            .flex_none()
            .p(px(16.))
            .gap(px(10.))
            .child(
                row()
                    .gap(px(8.))
                    .child(icon(i).draw().size(px(17.)))
                    .child(bold(title).text_size(px(15.)).line_height(px(21.)).flex_1()),
            )
            .child(
                prose("summary", a.summary(i))
                    .text_size(px(13.))
                    .line_height(px(19.)),
            )
            .child(
                column()
                    .gap(px(5.))
                    .child(meta("Status", self.badge(i)))
                    .child(meta("Source", div().child(source(i))))
                    .child(meta("Version", div().font_family(MONO).child(version(i)))),
            );
        if map.status(i) == Status::Chosen {
            summary = summary.child(
                row()
                    .child(label("Only this preview changed.").flex_1())
                    .child(
                        self.button("inspector-undo", "Undo choice", Cmd::Undo)
                            .text_color(rgb(BLUE))
                            .child("Undo"),
                    ),
            );
        }
        if i == Item::Replaced {
            summary = summary.child(row().child(self.action(
                "original",
                "View original",
                Cmd::Show(Item::FirstScan),
                false,
            )));
        } else if map.owner(i).is_some() {
            let mut actions = row().gap(px(8.)).flex_wrap().child(
                self.button(
                    "suggest",
                    "Suggest edit",
                    map.can_suggest().then_some(Cmd::Open(Dialog::Suggest)),
                )
                .bg(rgb(PAPER))
                .border_color(self.v.edge())
                .child(symbol(Icon::Edit).size(px(13.)))
                .child("Suggest edit…"),
            );
            if map.can_accept() {
                actions = actions.child(self.action(
                    "accept",
                    "Use this answer…",
                    Cmd::Open(Dialog::Accept),
                    true,
                ));
            }
            summary = summary.child(actions);
            if map.full() {
                summary = summary.child(prose(
                    "full",
                    "You’ve saved eight suggestions. Close this window to start over.",
                ));
            }
            if map.unresolved(i) {
                summary = summary.child(prose(
                    "cannot-change",
                    "Restore the files before changing this answer.",
                ));
            }
        }
        summary
    }

    pub(super) fn inspector(&self) -> Stateful<Div> {
        let a = self.a;
        let map = &a.map;
        let i = map.selected();
        let pinned = map.pins().contains(&i);
        let pin = if pinned { "Unpin" } else { "Pin" };
        let title = if map.note(i).is_some() {
            "Your note"
        } else {
            "Evidence"
        };
        let header = row()
            .flex_none()
            .h(px(36.))
            .bg(rgb(0xefeff2))
            .border_b_1()
            .border_color(self.v.edge())
            .px(px(10.))
            .gap(px(6.))
            .when(self.narrow, |d| {
                d.child(
                    self.button("return", "Back to map", Cmd::Map)
                        .child(symbol(Icon::Prev))
                        .child("Map"),
                )
            })
            .child(bold("Inspector").flex_1())
            .child(
                self.button(
                    "pin",
                    format!("{pin} {} · {}", a.title(i), version(i)),
                    Cmd::Pin,
                )
                .aria_toggled(pinned.into())
                .when(pinned, |d| d.bg(rgb(view::TINT)).text_color(rgb(BLUE)))
                .child(symbol(Icon::Pin))
                .child(pin),
            );
        let folder = || {
            column()
                .flex_none()
                .border_t_1()
                .border_color(self.v.edge())
                .px(px(8.))
                .pb(px(9.))
        };
        let content = self.scrolled(&a.inspector);
        let body = column()
            .id("evidence")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&a.inspector)
            .child(content.summary(i))
            .when(i == Item::Expiry, |d| {
                d.child(
                    content
                        .button(
                            "decision-links",
                            "Why keep the first deadline?",
                            (!map.checking()).then_some(Cmd::Decisions),
                        )
                        .track_focus(&a.decisions)
                        .justify_start()
                        .mx(px(8.))
                        .mb(px(8.))
                        .child(symbol(Icon::Branch))
                        .child(bold("Why keep the first deadline?").flex_1())
                        .child(symbol(Icon::Next)),
                )
            })
            .child(
                folder()
                    .child(content.section(title, a.evidence, Cmd::Evidence))
                    .when(a.evidence, |d| d.child(content.support(i))),
            )
            .when(!related(i).is_empty(), |d| {
                d.child(
                    folder()
                        .child(content.section("Related", a.related, Cmd::Related))
                        .when(a.related, |d| {
                            d.children(related(i).iter().map(|&r| content.entry(r)))
                        }),
                )
            });
        column()
            .id("inspector")
            .role(Role::Group)
            .aria_label(format!(
                "Inspector · {} · {} · {}",
                a.title(i),
                status(map.status(i)),
                version(i)
            ))
            .track_focus(&self.v.inspector)
            .focus_visible(|d| d.border_color(rgb(BLUE)))
            .flex_none()
            .bg(rgb(0xf7f7f9))
            .border_l_1()
            .border_color(self.v.edge())
            .when(self.narrow, |d| d.w_full())
            .when(!self.narrow, |d| {
                d.w(px(if self.compact { 324. } else { 348. }))
            })
            .child(header)
            .child(body)
    }
}
