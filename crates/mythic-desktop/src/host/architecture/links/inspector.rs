// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use super::layout::{state, status};
use super::*;

fn source_name(d: Decision) -> &'static str {
    match d {
        Decision::First => "Design review",
        Decision::Utc => "Task decision",
        Decision::Day => "Policy proposal",
        Decision::Week => "Agent suggestion",
        Decision::Restart => "Prior review",
    }
}

fn inset() -> Div {
    column()
        .flex_none()
        .ml(px(8.))
        .pl(px(9.))
        .border_l_2()
        .border_color(rgb(LINE))
        .gap(px(4.))
        .py(px(3.))
        .mb(px(6.))
}

impl Page<'_> {
    pub(super) fn toggle(
        &self,
        ui: &Ui<'_>,
        id: &'static str,
        name: &'static str,
        section: Section,
    ) -> Stateful<Div> {
        let open = self.trace.open.contains(&section);
        let inspected = self.trace.links.inspection();
        ui.button(id, name, Cmd::Link(Act::Toggle(section)))
            .aria_expanded(open)
            .on_key_down(ui.cx.listener(move |v, e: &KeyDownEvent, w, cx| {
                let k = &e.keystroke;
                if !k.modifiers.modified()
                    && matches!(k.key.as_str(), "left" | "right")
                    && v.architecture
                        .as_deref()
                        .and_then(State::trace)
                        .is_some_and(|t| t.links.is_current(&inspected))
                {
                    cx.stop_propagation();
                    if (k.key == "right") != open {
                        v.link_action(Act::Toggle(section), w, cx);
                    }
                }
            }))
    }

    fn group(
        &self,
        ui: &Ui<'_>,
        name: &'static str,
        section: Section,
        body: impl FnOnce(Div) -> Div,
    ) -> Div {
        let open = self.trace.open.contains(&section);
        column()
            .flex_none()
            .px(px(10.))
            .py(px(4.))
            .border_t_1()
            .border_color(rgb(LINE))
            .child(
                self.toggle(ui, name, name, section)
                    .justify_start()
                    .h(px(24.))
                    .px_0()
                    .child(icon(if open { Icon::Down } else { Icon::Next }))
                    .child(bold(name)),
            )
            .when(open, body)
    }

    fn disclosure(
        &self,
        ui: &Ui<'_>,
        section: Section,
        name: &'static str,
        hint: impl Into<gpui::SharedString>,
        i: Icon,
        body: impl FnOnce() -> Div,
    ) -> Div {
        let open = self.trace.open.contains(&section);
        let hint = hint.into();
        column()
            .flex_none()
            .child(
                self.toggle(ui, name, name, section)
                    .h(px(26.))
                    .px_0()
                    .aria_label(format!("{name}, {hint}"))
                    .when(section == Section::Policy, |d| {
                        d.track_focus(&self.trace.policy)
                    })
                    .child(icon(i))
                    .child(div().flex_1().truncate().child(name))
                    .child(small(hint))
                    .child(icon(if open { Icon::Down } else { Icon::Next })),
            )
            .when(open, |d| d.child(body()))
    }

    pub(super) fn inspector(&self) -> Stateful<Div> {
        let t = self.trace;
        let n = narrow(self.window);
        let link = self.data.selected().link();
        let header = row()
            .flex_none()
            .h(px(31.))
            .px(px(10.))
            .gap(px(5.))
            .border_b_1()
            .border_color(rgb(LINE))
            .when(n, |d| {
                d.child(self.ghost(
                    "back-to-change",
                    "Back to change (Esc)",
                    Act::Pane(false),
                    Icon::Prev,
                    true,
                ))
            })
            .child(bold("Inspector"));
        let pane = column()
            .id("decision-inspector")
            .role(Role::Group)
            .aria_label("Decision inspector")
            .track_focus(&self.ui.v.inspector)
            .bg(rgb(PAPER))
            .flex_none()
            .border_l_1()
            .border_color(rgb(LINE))
            .when(n, |d| d.w_full())
            .when(!n, |d| {
                d.w(px(if self.window.viewport_size().width < px(850.) {
                    314.
                } else {
                    344.
                }))
            });
        let Some(link) = link else {
            return pane
                .child(header)
                .child(
                    prose("unknown-heading", "Rename the queue helper · 42 r1")
                        .font_weight(EMPHASIS)
                        .p(px(12.)),
                )
                .child(prose("no-rationale", "Rationale unknown").px(px(12.)));
        };
        let d = link.decision();
        let s = d.statement();
        let pinned = self.data.pins().iter().any(|l| l.decision() == d);
        let index = link.change().links().take_while(|l| *l != link).count() + 1;
        let counter = format!("{index} / {}", link.change().links().count());
        let header = header
            .child(self.ghost(
                "previous-decision",
                "Previous decision (↑)",
                Act::Step(false),
                Icon::Down,
                true,
            ))
            .child(small(counter))
            .child(self.ghost(
                "next-decision",
                "Next decision (↓)",
                Act::Step(true),
                Icon::Down,
                true,
            ))
            .child(div().flex_1())
            .child(
                self.ghost(
                    "pin-decision",
                    if pinned {
                        "Unpin decision (P)"
                    } else {
                        "Pin decision (P)"
                    },
                    Act::Pin,
                    Icon::Pin,
                    true,
                )
                .aria_toggled(pinned.into())
                .when(pinned, |b| b.bg(rgb(SELECTED))),
            );
        let ui = self.ui.scrolled(&t.right);
        let mut body = column()
            .id("decision-scroll")
            .track_scroll(&t.right)
            .overflow_y_scroll()
            .flex_1()
            .min_h_0()
            .child(self.summary(link))
            .child(self.group(&ui, "Evidence", Section::Evidence, |g| {
                self.evidence(&ui, link, g)
            }))
            .child(self.group(&ui, "Linked changes", Section::Changes, |g| {
                g.children(d.links().map(|l| {
                    let c = l.change();
                    ui.button(
                        ("linked-change", usize::from(l.original().0)),
                        format!("{} · {}", c.title(), c.record()),
                        Cmd::Link(Act::Show(Selection::Linked(l))),
                    )
                    .px_0()
                    .aria_toggled((l == link).into())
                    .child(icon(Icon::Branch))
                    .child(div().flex_1().truncate().child(c.title()))
                    .child(small(c.record().to_string()))
                    .child(icon(if l == link {
                        Icon::Check
                    } else {
                        Icon::Next
                    }))
                }))
            }));
        body = body.child(self.group(&ui, "Architecture", Section::Architecture, |g| {
            self.architecture(&ui, link, g)
        }));
        // Keep the exact decision, revision and state fixed while reading long evidence.
        pane.aria_label(format!("{} · {} · {}", s.title, s.record, state(d)))
            .child(header)
            .child(
                row()
                    .flex_none()
                    .px(px(10.))
                    .pt(px(8.))
                    .pb(px(4.))
                    .gap(px(5.))
                    .child(icon(Icon::Branch))
                    .child(bold(s.title).flex_1().min_w_0()),
            )
            .when(t.right.offset().y < px(-10.), |p| {
                p.child(
                    row()
                        .px(px(13.))
                        .pb(px(4.))
                        .gap(px(8.))
                        .child(small(s.record.to_string()))
                        .child(status(d)),
                )
            })
            .child(body)
    }

    fn summary(&self, link: Link) -> Div {
        let d = link.decision();
        let why = match d {
            Decision::First => {
                "Mira chose one deadline per job so repeated retries can’t keep a job in the queue forever."
            }
            Decision::Utc => {
                "Mira let the agent choose the timestamp format. The agent chose UTC so workers compare the same instant."
            }
            Decision::Day => {
                "Relay sets the time limit. Nothing in the review adopts a duration. A second proposal asks for seven days."
            }
            Decision::Week => {
                "The agent proposed a longer window. Neither duration has been adopted."
            }
            Decision::Restart => {
                "This earlier decision allowed each attempt its own time limit. Decision 31 r2 replaced it."
            }
        };
        let changed = self.data.current(link).is_some();
        let draft = self.trace.draft(link);
        let by = if changed {
            "your edit"
        } else {
            "agent proposal"
        };
        let value = format!("{} · {by}", relation(self.data.relation(link)));
        column()
            .flex_none()
            .px(px(11.))
            .pb(px(8.))
            .gap(px(4.))
            .child(prose("decision-summary", why))
            .child(
                row()
                    .gap(px(7.))
                    .child(label("Decision").w(px(58.)).text_right())
                    .child(status(d)),
            )
            .child(
                row()
                    .gap(px(7.))
                    .child(label("Version").w(px(58.)).text_right())
                    .child(small(d.statement().record.to_string())),
            )
            .child(
                row()
                    .gap(px(7.))
                    .child(label("Link").w(px(58.)).text_right())
                    .child(prose("link-state", value).flex_1().truncate())
                    .when(draft.is_none(), |b| {
                        b.child(self.ghost(
                            "edit-link",
                            "Edit link (E)",
                            Act::Edit,
                            Icon::Edit,
                            true,
                        ))
                        .when(changed, |b| {
                            b.child(self.ghost(
                                "undo-link",
                                "Undo link edit",
                                Act::Undo,
                                Icon::Refresh,
                                true,
                            ))
                        })
                    }),
            )
            .when_some(draft, |b, draft| b.child(self.editor(draft)))
    }

    fn editor(&self, draft: &Draft) -> Stateful<Div> {
        let name = format!("Link to change {}", draft.link.change().record());
        let ui = self.ui.scrolled(&self.trace.right);
        let choice = relation(draft.relation);
        let select = ui
            .button(
                "link-relation",
                format!("{name}, {choice}"),
                Cmd::Link(Act::Menu(Menu::Relation)),
            )
            .w_full()
            .border_color(self.ui.v.edge())
            .child(div().flex_1().child(choice))
            .child(icon(Icon::Down));
        column()
            .id("link-editor")
            .track_focus(&self.trace.editor)
            .flex_none()
            .gap(px(5.))
            .pt(px(8.))
            .border_t_1()
            .border_color(rgb(LINE))
            .child(bold(name))
            .child(self.menu(Menu::Relation, select))
            .child(bold("Reason"))
            .child(ui.v.input_box("What did the original link miss?", 76., ui.cx))
            .child(
                prose(
                    "link-effect",
                    format!(
                        "Only this window changes. The decision stays {}.",
                        state(draft.link.decision())
                    ),
                )
                .text_color(rgb(DIM))
                .text_size(px(11.)),
            )
            .when_some(self.trace.error, |d, e| {
                d.child(
                    prose("link-error", e)
                        .role(Role::Alert)
                        .text_color(rgb(0x952c20)),
                )
            })
            .child(
                row()
                    .justify_end()
                    .gap(px(6.))
                    .child(
                        ui.button("cancel-link", "Cancel", Cmd::Link(Act::Cancel))
                            .child("Cancel"),
                    )
                    .child(
                        ui.button(
                            "save-link",
                            "Save link (Command or Control + Enter)",
                            Cmd::Link(Act::Save),
                        )
                        .bg(rgb(TEXT))
                        .text_color(rgb(PAPER))
                        .child(if cfg!(target_os = "macos") {
                            "Save link  ⌘↵"
                        } else {
                            "Save link  Ctrl ↵"
                        }),
                    ),
            )
    }

    fn evidence(&self, ui: &Ui<'_>, link: Link, g: Div) -> Div {
        let d = link.decision();
        let s = d.statement();
        let count = self.data.history(link).count();
        g.child(self.disclosure(
            ui,
            Section::Source,
            source_name(d),
            "Source",
            Icon::Sheet,
            || {
                let by = match s.adoption {
                    Adoption::Explicit => format!("Mira · explicit adoption · {}", s.source),
                    Adoption::Delegated { grant } => {
                        format!("Agent · grant {grant} · timestamp format only")
                    }
                    Adoption::Proposed => "No adoption recorded".into(),
                    Adoption::Superseded { .. } => {
                        format!("Earlier explicit adoption · Mira · {}", s.source)
                    }
                };
                inset().child(prose("decision-quote", s.excerpt)).child(
                    prose("authority", by)
                        .text_color(rgb(DIM))
                        .text_size(px(11.)),
                )
            },
        ))
        .child(self.disclosure(
            ui,
            Section::History,
            "Link history",
            format!("{count} {}", if count == 1 { "edit" } else { "edits" }),
            Icon::Clock,
            || {
                let text = format!(
                    "Link {} · {}\nAgent proposal · {} · {}\nDecision {} → Change {}",
                    link.original(),
                    relation(link.proposal()),
                    source_name(d),
                    s.source,
                    s.record,
                    link.change().record()
                );
                inset()
                    .child(prose("original-link", text))
                    .children(self.data.history(link).map(|e| {
                        let undone = if e.undone { " · Undone" } else { "" };
                        let text = gpui::SharedString::from(format!(
                            "r{} · You · {}{undone}\n{}",
                            e.record.1,
                            relation(e.relation),
                            e.reason
                        ));
                        div()
                            .id(("correction", usize::from(e.record.1)))
                            .role(Role::Label)
                            .aria_value(text.clone())
                            .child(text)
                    }))
            },
        ))
        .when_some(d.conflict(), |g, other| {
            g.child(self.disclosure(
                ui,
                Section::Conflict,
                "Conflicting proposal",
                if other == Decision::Day {
                    "1 day"
                } else {
                    "7 days"
                },
                Icon::Alert,
                || {
                    let one = other == Decision::Day;
                    let name = if one {
                        "Inspect one day"
                    } else {
                        "Inspect seven days"
                    };
                    let s = other.statement();
                    inset()
                        .border_color(rgb(0xf2bf64))
                        .child(
                            prose(
                                "competing-title",
                                format!("{} · {}", source_name(other), s.record),
                            )
                            .font_weight(EMPHASIS),
                        )
                        .child(prose("other-proposal", s.excerpt))
                        .child(
                            prose("durations", "Neither duration has been adopted.")
                                .text_color(rgb(DIM)),
                        )
                        .child(
                            ui.button(
                                "compare-proposal",
                                name,
                                Cmd::Link(Act::Show(Selection::Linked(if one {
                                    DAY
                                } else {
                                    WEEK
                                }))),
                            )
                            .justify_start()
                            .child(name)
                            .child(icon(Icon::Next)),
                        )
                },
            ))
        })
    }

    fn architecture(&self, ui: &Ui<'_>, link: Link, g: Div) -> Div {
        let evidence = link.evidence();
        g.when(evidence.contains(&Evidence::Policy), |g| {
            g.child(self.disclosure(
                ui,
                Section::Policy,
                "Who sets expiry?",
                "Relay",
                Icon::Apps,
                || self.policy(ui, link),
            ))
        })
        .when(evidence.contains(&Evidence::Flow), |g| {
            g.child(self.disclosure(
                ui,
                Section::Event,
                "Gateway sent a job",
                "Event 7",
                Icon::Clock,
                || self.event(),
            ))
        })
    }

    fn policy(&self, ui: &Ui<'_>, link: Link) -> Div {
        let policy = Evidence::Policy.item();
        let retention = Evidence::Responsibility.item();
        let summary = "Relay sets the limit. Spool holds the job.";
        inset()
            .child(prose("policy-summary", summary).font_weight(EMPHASIS))
            .when_some(policy.document(), |d, (file, id, text)| {
                let refs = format!(
                    "{file} · {id} r1\nPolicy · {}   /   Retention · {}",
                    version(policy),
                    version(retention)
                );
                d.child(prose("policy-source", text.trim())).child(
                    prose("policy-refs", refs)
                        .text_color(rgb(DIM))
                        .text_size(px(11.)),
                )
            })
            .when(link != DAY, |d| {
                let act = Cmd::Link(Act::Show(Selection::Linked(DAY)));
                d.child(
                    ui.button("day-proposal", "One-day proposal", act)
                        .justify_start()
                        .child("One-day proposal")
                        .child(icon(Icon::Next)),
                )
            })
    }

    fn event(&self) -> Div {
        let flow = Evidence::Flow.item();
        let limit = "The test recorded one transfer. It didn’t measure how long the job waited.";
        inset()
            .when_some(flow.document(), |d, (file, id, text)| {
                let refs = format!("{file} · {id} r1   /   Flow · {}", version(flow));
                d.child(prose("flow-source", text.trim()))
                    .child(prose("flow-limits", limit))
                    .child(
                        prose("flow-refs", refs)
                            .text_color(rgb(DIM))
                            .text_size(px(11.)),
                    )
            })
            .when(self.ui.a.map.excerpts().is_some(), |d| {
                let location = version(Evidence::Location.item());
                let caption = format!("Location · {location} links the queue header only.");
                d.child(
                    prose("location", caption)
                        .text_color(rgb(DIM))
                        .text_size(px(11.)),
                )
            })
    }
}
