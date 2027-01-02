// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use super::*;
use gpui::relative;
use model::freshness::{Freshness, Rule, retry_link};

// sRGB equivalents of the approved OKLCH timeline and diff colors.
const INK: u32 = 0x1b1b1b;
const EXTENDED: u32 = 0xffb86a;
const REMOVED: u32 = 0xffa2a2;
const ADDED: u32 = 0x7bf1a8;
const BAND: u32 = 0xf7f7f7;

fn cmd(action: Action) -> Cmd {
    Cmd::Link(Act::Compare(action))
}

struct Row {
    icon: Icon,
    title: &'static str,
    kind: &'static str,
    revision: String,
    source: &'static str,
    status: Freshness,
}

impl Row {
    fn new(claim: Claim, snapshot: Snapshot) -> Self {
        let evidence = snapshot.evidence(claim);
        let (icon, title, kind, revision, source) = match evidence.target {
            Target::Working(s) => (
                Icon::Sheet,
                "Retry deadline",
                "Working",
                s.to_string(),
                "retry.rs · 18",
            ),
            Target::Tested(s) => (
                Icon::Pulse,
                "Deadline check",
                "Tested",
                s.to_string(),
                "One-hour limit",
            ),
            Target::Adopted(r) => (
                Icon::Pin,
                "Keep the first deadline",
                "Adopted",
                format!("Decision {} r{}", r.0, r.1),
                "Source 51 r1",
            ),
            Target::Observed(r) => (
                Icon::Branch,
                "Gateway to Spool",
                "Observed",
                format!("Transfer {} r{}", r.0, r.1),
                "Event 7",
            ),
            Target::Proposed(r) => (
                Icon::Clock,
                "Seven-day expiry",
                "Proposed",
                format!("Decision {} r{}", r.0, r.1),
                "Source 55 r1",
            ),
        };
        Self {
            icon,
            title,
            kind,
            revision,
            source,
            status: evidence.freshness,
        }
    }

    fn state(&self) -> &'static str {
        match self.status {
            Freshness::Pending => "Pending",
            Freshness::Current => "Current",
            Freshness::Stale => "Stale",
        }
    }

    fn badge(&self) -> Div {
        let (color, i) = match self.status {
            Freshness::Current => (0x6ee7b7, Icon::Check),
            Freshness::Pending => (0xfdba74, Icon::Clock),
            Freshness::Stale => (0xfdba74, Icon::Alert),
        };
        row()
            .flex_none()
            .gap(px(4.))
            .text_size(px(11.))
            .child(
                row()
                    .justify_center()
                    .size(px(14.))
                    .rounded_full()
                    .bg(rgb(color))
                    .child(icon(i).size(px(12.))),
            )
            .child(self.state())
    }
}

fn bar() -> Div {
    row()
        .flex_none()
        .h(px(27.))
        .px(px(8.))
        .gap(px(5.))
        .border_b_1()
        .border_color(rgb(LINE))
}

fn band() -> Div {
    bar()
        .h(px(22.))
        .border_t_1()
        .bg(rgb(BAND))
        .text_size(px(11.))
        .text_color(rgb(DIM))
}

fn timeline(snapshot: Snapshot) -> Stateful<Div> {
    let extends = snapshot.latest.rule != Rule::Saved;
    let track = |label, rule: Rule| {
        let long = rule != Rule::Saved;
        row().h(px(17.)).child(small(label).w(px(50.))).child(
            div().flex_1().mr(px(42.)).child(
                div()
                    .relative()
                    .h(px(5.))
                    .w(relative(if long { 1. } else { 60. / 105. }))
                    .bg(rgb(if long { EXTENDED } else { INK }))
                    .child(
                        bold(rule.prediction())
                            .absolute()
                            .left_full()
                            .ml(px(6.))
                            .top(px(-6.))
                            .text_size(px(11.))
                            .whitespace_nowrap(),
                    ),
            ),
        )
    };
    let answer = if extends {
        "Retry may add 45 minutes. The last test covers r3."
    } else {
        "Yes. The r3 test confirms the original 10:00 deadline."
    };
    let summary = format!(
        "Does retry still keep the deadline? {answer} One-hour prediction. Queued at 09:00, retry at 09:45. Held 10:00. Latest {}.",
        snapshot.latest.rule.prediction()
    );
    let axis = row()
        .ml(px(50.))
        .h(px(15.))
        .relative()
        .child(
            row()
                .flex_1()
                .mr(px(42.))
                .child(small("09:00").w(relative(45. / 105.)))
                .child(small("09:45 retry")),
        )
        .child(small("1 h limit · Prediction").absolute().right_0());
    let marker = div()
        .absolute()
        .left(px(50.))
        .right(px(42.))
        .top_0()
        .bottom_0()
        .child(
            div()
                .relative()
                .left(relative(45. / 105.))
                .h_full()
                .w(px(1.))
                .bg(rgb(0x868686)),
        );
    column()
        .id("deadline-comparison")
        .role(Role::Group)
        .aria_label(summary)
        .flex_none()
        .p(px(8.))
        .child(bold("Does retry still keep the deadline?").text_size(px(14.)))
        .child(div().mt(px(2.)).mb(px(4.)).child(answer))
        .child(axis)
        .child(
            column()
                .relative()
                .child(track("Held", Rule::Saved))
                .child(track("Latest", snapshot.latest.rule))
                .child(marker),
        )
}

impl Page<'_> {
    pub(in super::super) fn comparison(&self, root: Stateful<Div>, r: &Review) -> Stateful<Div> {
        let header = bar()
            .bg(rgb(BASE))
            .h(px(30.))
            .child(icon(Icon::Layers))
            .child(bold("Dispatch"))
            .child(
                self.ui
                    .button(
                        "return-changes",
                        "Return to Changes (Esc)",
                        cmd(Action::Exit),
                    )
                    .child("Changes"),
            )
            .child(small("/"))
            .child("Compare")
            .child(div().flex_1())
            .child(
                self.menu(
                    Menu::Replay,
                    self.ui
                        .button(
                            "comparison-cases",
                            "Try a change",
                            Cmd::Link(Act::Menu(Menu::Replay)),
                        )
                        .child("Try a change")
                        .child(icon(Icon::Down)),
                ),
            );
        let mut root = root
            .aria_label("Dispatch · Compare evidence")
            .text_color(rgb(INK))
            .line_height(px(16.))
            .child(header);
        if let Some(snapshot) = r.snapshot() {
            root = root.child(
                row()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .when(!narrow(self.window) || !r.detail, |d| {
                        d.child(self.records(r, snapshot))
                    })
                    .when(!narrow(self.window) || r.detail, |d| {
                        d.child(self.evidence_pane(r, snapshot))
                    }),
            );
        } else {
            let (title, message, retry) = match r.mode {
                Mode::Ready | Mode::Missing(_) => (
                    "History incomplete",
                    "Only the held revision is verified. Later changes are unknown.",
                    "Replay sample",
                ),
                Mode::Empty => (
                    "No newer changes",
                    "You’re viewing main r2. Your held revision is unchanged.",
                    "Replay edit",
                ),
                Mode::Loading => (
                    "Loading evidence…",
                    "Checking the sample history for main r2.",
                    "",
                ),
            };
            root = root.child(
                column()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(px(6.))
                    .px(px(12.))
                    .child(
                        prose("comparison-message", title)
                            .role(Role::Status)
                            .aria_label(title)
                            .font_weight(EMPHASIS),
                    )
                    .child(prose("comparison-hint", message))
                    .when(!retry.is_empty(), |d| {
                        d.child(
                            self.ui
                                .button("replay-comparison", retry, cmd(Action::Recover))
                                .track_focus(&self.trace.retry)
                                .border_color(rgb(LINE))
                                .child(retry),
                        )
                    }),
            );
        }
        root.child(
            row()
                .h(px(22.))
                .flex_none()
                .bg(rgb(BASE))
                .border_t_1()
                .border_color(rgb(LINE))
                .px(px(8.))
                .gap(px(12.))
                .text_color(rgb(DIM))
                .text_size(px(11.))
                .child(
                    prose("comparison-status", r.notice)
                        .role(Role::Status)
                        .aria_label(r.notice)
                        .flex_1()
                        .truncate(),
                )
                .when(!narrow(self.window) && r.snapshot().is_some(), |d| {
                    d.child("Navigate  ↑ ↓")
                        .child("Switch branch  B")
                        .child("Switch pane  F6")
                        .child("Pin  P")
                }),
        )
    }

    fn records(&self, r: &Review, s: Snapshot) -> Div {
        let ui = self.ui.scrolled(&r.left);
        let width = f32::from(self.window.viewport_size().width);
        let compact = width < 736. && !narrow(self.window) || width < 474.;
        let wide = width >= 1030.;
        let state = if compact { 59. } else { 82. };
        let revision = if compact { 92. } else { 121. };
        let status = if compact { 65. } else { 78. };
        let show_state = width >= 376.;
        let pending = if s.latest.source == s.analyzed {
            "Analysis done"
        } else {
            "1 pending"
        };
        let heading = bar()
            .child(icon(Icon::Branch))
            .child(small("Held"))
            .child(bold("main r2"))
            .child(small("→"))
            .child(
                self.menu(
                    Menu::Branches,
                    self.ui
                        .button(
                            "comparison-branch",
                            format!("Compare branch {} (B)", s.latest.source),
                            Cmd::Link(Act::Menu(Menu::Branches)),
                        )
                        .child(s.latest.source.to_string())
                        .child(icon(Icon::Down)),
                ),
            )
            .child(div().flex_1())
            .child(
                prose("analysis-queue", pending)
                    .text_size(px(11.))
                    .text_color(rgb(DIM)),
            );
        let group = if r.branch == Branch::Retry {
            "Affected"
        } else {
            "Compared"
        };
        let mut list = column()
            .id("comparison-claims")
            .role(Role::Group)
            .aria_label("Branch evidence")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&r.left)
            .child(timeline(s))
            .child(
                band()
                    .child(bold(group).flex_1())
                    .when(show_state, |d| d.child(div().w(px(state)).child("State")))
                    .child(div().w(px(revision)).child("Revision"))
                    .when(wide, |d| d.child(div().w(px(154.)).child("Source")))
                    .child(div().w(px(status)).child("Analysis")),
            );
        for (index, claim) in CLAIMS.into_iter().enumerate() {
            if claim == Claim::Decision {
                list = list.child(band().child(bold("Unchanged evidence")));
            }
            let item = Row::new(claim, s);
            let selected = claim == r.selected;
            let badge = item.badge();
            list = list.child(
                ui.button(
                    ("claim", index),
                    format!(
                        "{}, {}, {}, {}, {}",
                        item.title,
                        item.kind,
                        item.revision,
                        item.source,
                        item.state()
                    ),
                    cmd(Action::Select(claim)),
                )
                .aria_toggled(selected.into())
                .relative()
                .rounded_none()
                .h(px(25.))
                .px(px(7.))
                .gap(px(5.))
                .when(compact, |d| d.text_size(px(11.)))
                .when(selected, |d| {
                    d.track_focus(&self.trace.selected).bg(rgb(SELECTED)).child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .bottom_0()
                            .w(px(2.))
                            .bg(rgb(INK)),
                    )
                })
                .when(!compact, |d| d.child(icon(item.icon)))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .when(selected, |d| d.font_weight(EMPHASIS))
                        .child(item.title),
                )
                .when(show_state, |d| d.child(small(item.kind).w(px(state))))
                .child(
                    div()
                        .w(px(revision))
                        .text_size(px(11.))
                        .child(item.revision),
                )
                .when(wide, |d| d.child(small(item.source).w(px(154.))))
                .child(badge.w(px(status))),
            );
        }
        let other = r.branch.other();
        if let Ok(alternative) = r.model.snapshot(other) {
            let latest = alternative.latest;
            let note = if latest.rule == Rule::Saved {
                "Keeps the deadline · 10:00"
            } else {
                "Restarts the clock · 10:45"
            };
            list = list.child(band().child(bold("Other branch"))).child(
                ui.button(
                    "other-branch",
                    format!("Compare {}. {note}", latest.source),
                    cmd(Action::Switch(other)),
                )
                .child(icon(Icon::Branch))
                .child(bold(latest.source.to_string()))
                .child(small(note).flex_1().truncate())
                .child("Compare")
                .child(icon(Icon::Next)),
            );
        }
        column().flex_1().min_w_0().child(heading).child(list)
    }
}

fn part() -> Div {
    column()
        .flex_none()
        .px(px(10.))
        .py(px(6.))
        .border_b_1()
        .border_color(rgb(LINE))
}

fn field(
    id: &'static str,
    name: &'static str,
    value: impl Into<gpui::SharedString>,
) -> Stateful<Div> {
    let value = value.into();
    row()
        .id(id)
        .role(Role::Label)
        .aria_value(format!("{name} {value}"))
        .h(px(18.))
        .child(small(name).w(px(60.)))
        .child(value)
}

fn source(claim: Claim, s: Snapshot) -> Div {
    let body = column().gap(px(2.)).mt(px(3.));
    match claim {
        Claim::Deadline => {
            let rule = s.latest.rule;
            body.child(
                prose("retry-location", "retry.rs · line 18")
                    .text_color(rgb(DIM))
                    .text_size(px(11.)),
            )
            .when(rule != Rule::Saved, |d| {
                d.child(
                    prose("deadline-old", "− job.deadline")
                        .bg(rgb(REMOVED))
                        .px(px(6.))
                        .py(px(1.))
                        .font_family("monospace"),
                )
            })
            .child(
                prose(
                    "deadline-code",
                    format!(
                        "{}{}",
                        if rule == Rule::Saved { "" } else { "+ " },
                        rule.expression()
                    ),
                )
                .when(rule != Rule::Saved, |d| d.bg(rgb(ADDED)))
                .px(px(6.))
                .py(px(1.))
                .font_family("monospace"),
            )
            .child(field("held-source", "Held", "main r2 · Integrated"))
            .child(field(
                "latest-source",
                "Latest",
                format!("{} · Working", s.latest.source),
            ))
        }
        Claim::Check => body
            .child(field("check-case", "Case", "One-hour limit"))
            .child(field("check-retry", "Retry", "09:45"))
            .child(field("check-expected", "Expected", "10:00"))
            .child(field(
                "check-result",
                "Result",
                format!("10:00 · Passed at {}", s.tested),
            )),
        Claim::Transfer => body
            .child(prose(
                "transfer-source",
                "Synthetic event 7. Gateway sent a job to Spool.",
            ))
            .child(prose("transfer-record", "observation.txt · 13 r1").text_color(rgb(DIM))),
        Claim::Decision | Claim::Proposal => {
            let decision = if claim == Claim::Decision {
                Decision::First
            } else {
                Decision::Week
            };
            let statement = decision.statement();
            body.child(prose("decision-excerpt", statement.excerpt))
                .child(
                    prose(
                        "statement-source",
                        format!("Source {} · {}", statement.source, layout::state(decision)),
                    )
                    .text_color(rgb(DIM)),
                )
        }
    }
}

impl Page<'_> {
    fn impact(&self, claim: Claim) -> String {
        match claim {
            Claim::Deadline | Claim::Decision => {
                let link = retry_link(self.data).map_or_else(
                    || "Link unavailable".to_owned(),
                    |(record, kind)| format!("Link {} r{} · {}", record.0, record.1, relation(kind)),
                );
                let held = Comparison::HELD;
                let mut text = format!(
                    "Decision 31 r2 requires the first deadline. {link} · Change {} r{}.",
                    held.0, held.1
                );
                if claim == Claim::Decision && let Some(display) = Decision::First.links()
                    .find(|l| l.change() == ProductChange::Display)
                {
                    let record = self.data.current(display).map_or_else(|| display.original(), |c| c.record);
                    let kind = relation(self.data.relation(display));
                    text.push_str(&format!(" Link {} r{} · {kind} · Change 41 r1.", record.0, record.1));
                }
                text
            }
            Claim::Check => "A passed check does not establish deployment or observed expiry.".into(),
            Claim::Transfer => "Transfer 28 r1 records the flow. Review 12 r1 assigns expiry policy to Relay.".into(),
            Claim::Proposal => "Decision 7 r1 proposes one day. Decision 31 r2 superseded the restart rule in 34 r3.".into(),
        }
    }

    fn evidence_pane(&self, r: &Review, s: Snapshot) -> Stateful<Div> {
        let claim = r.selected;
        let item = Row::new(claim, s);
        let pinned = r.pins.contains(&s.evidence(claim).target);
        let pin_name = if pinned {
            "Unpin this revision (P)"
        } else {
            "Pin this revision (P)"
        };
        let header = bar()
            .when(narrow(self.window), |d| {
                d.child(
                    self.ui
                        .button(
                            "comparison-back",
                            "Back to comparison (Esc)",
                            cmd(Action::Pane(false)),
                        )
                        .child(icon(Icon::Left))
                        .child("Compare"),
                )
            })
            .when(!narrow(self.window), |d| d.child(bold("Evidence")))
            .child(div().flex_1())
            .child(small(format!("{} of {}", r.position() + 1, CLAIMS.len())))
            .child(
                self.ghost("pin-evidence", pin_name, Act::Pin, Icon::Pin, true)
                    .aria_toggled(pinned.into())
                    .when(pinned, |d| d.bg(rgb(SELECTED))),
            );
        let info = part()
            .child(
                prose("claim-name", item.title)
                    .font_weight(EMPHASIS)
                    .text_size(px(13.)),
            )
            .child(
                row()
                    .mt(px(3.))
                    .child(small(format!("{} · {}", item.kind, item.revision)))
                    .child(div().flex_1())
                    .child(item.badge()),
            );
        let (title, reason) = match claim {
            Claim::Deadline => (
                "Source comparison",
                match item.status {
                    Freshness::Pending => {
                        "The edit appears to restart the clock. Analysis is pending."
                    }
                    _ if s.latest.rule == Rule::Saved => {
                        "The retry reads the saved deadline. The check covers this revision."
                    }
                    _ => "Analysis confirms the clock restarts. The last check still covers r3.",
                },
            ),
            Claim::Check => (
                "Test result",
                if item.status == Freshness::Stale {
                    "This result predates the edit. It cannot verify the new deadline."
                } else {
                    "This check covers keep-time r3 only."
                },
            ),
            Claim::Decision => (
                "Decision source",
                "The decision still stands. Review its links to the queue and retry changes.",
            ),
            Claim::Transfer => (
                "Observation",
                "Event 7 records one handoff. It says nothing about when the job expired.",
            ),
            Claim::Proposal => (
                "Proposal source",
                "The one-day and seven-day proposals still conflict. Neither sets the duration.",
            ),
        };
        let ui = self.ui.scrolled(&r.right);
        let disclosure = |id, title, section| {
            let open = self.trace.open.contains(&section);
            part().child(
                self.toggle(&ui, id, title, section)
                    .px_0()
                    .h(px(21.))
                    .justify_start()
                    .child(icon(if open { Icon::Down } else { Icon::Next }))
                    .child(bold(title)),
            )
        };
        let why = if matches!(claim, Claim::Deadline | Claim::Check) {
            "What changed?"
        } else {
            "What still holds?"
        };
        let body = column()
            .id("evidence-sections")
            .flex_1()
            .min_h_0()
            .track_scroll(&r.right)
            .overflow_y_scroll()
            .child(
                part()
                    .child(bold(why))
                    .child(prose("claim-reason", reason).mt(px(3.))),
            )
            .child(
                disclosure("claim-source", title, Section::ComparisonSource)
                    .when(self.trace.open.contains(&Section::ComparisonSource), |d| {
                        d.child(source(claim, s))
                    }),
            )
            .child(
                disclosure("claim-impact", "Why it matters", Section::Impact)
                    .when(self.trace.open.contains(&Section::Impact), |d| {
                        d.child(prose("claim-context", self.impact(claim)))
                    }),
            )
            .child(
                disclosure(
                    "claim-history",
                    "Comparison history",
                    Section::ComparisonHistory,
                )
                .when(self.trace.open.contains(&Section::ComparisonHistory), |d| {
                    history(d, s.latest.source)
                }),
            );
        column()
            .id("comparison-inspector")
            .role(Role::Group)
            .aria_label(format!(
                "{}, {} · {}, {}",
                item.title,
                item.kind,
                item.revision,
                item.state()
            ))
            .track_focus(&self.ui.v.inspector)
            .bg(rgb(PAPER))
            .flex_none()
            .border_l_1()
            .border_color(rgb(LINE))
            .when(narrow(self.window), |d| d.w_full())
            .when(!narrow(self.window), |d| {
                d.w(px(
                    (f32::from(self.window.viewport_size().width) * 0.32).clamp(262., 342.)
                ))
            })
            .child(header)
            .child(info)
            .child(body)
    }
}

fn history(d: Div, source: model::freshness::Source) -> Div {
    let (history, operation, record) = match source.branch {
        Branch::Retry => ("A", 81, 91),
        Branch::KeepTime => ("B", 82, 92),
    };
    let rev = source.revision;
    d.child(field("scope", "Viewing", source.to_string()))
        .child(field(
            "scope-task",
            "Task",
            format!("{history} · Operation {operation} r{rev}"),
        ))
        .child(field("scope-event", "Event", format!("{history} / {rev}")))
        .child(field("scope-record", "Record", format!("{record} r{rev}")))
        .child(
            prose(
                "synthetic-scope",
                "Sample source update only. No live agent.",
            )
            .text_size(px(11.))
            .text_color(rgb(DIM)),
        )
}
