// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use super::*;
use editor::{INTRODUCED, RUN, TESTED};

pub(super) struct OptionRow {
    name: String,
    hint: String,
    pub action: Action,
}

#[derive(Default)]
pub(super) struct Draft {
    rule: Option<bool>,
    working: Option<Field>,
    pub saved: Option<String>,
}

impl Draft {
    pub fn can_keep(&self, field: &Field) -> bool {
        !field.composing()
            && !field.text.trim().is_empty()
            && self.saved.as_ref() != Some(&field.text)
    }

    pub fn can_revert(&self, field: &Field) -> bool {
        !field.composing() && field.text != self.baseline()
    }

    pub fn baseline(&self) -> &str {
        self.saved.as_deref().unwrap_or(if self.rule == Some(true) {
            "Check the risk of reporting “Stopped” after parent exit. The recorded test still found a child. Compare that rule with waiting for verified exit."
        } else {
            "Show “Stopping” when the request is sent. If access changes while the child remains, explain why the stop is unconfirmed. Show “Stopped” after both exits are verified.\n\nCheck acknowledgment and disconnect. Confirm unrelated tasks continue."
        })
    }
    pub fn label(&self) -> &'static str {
        if self
            .working
            .as_ref()
            .is_some_and(|field| field.text != self.baseline())
        {
            "Resume draft"
        } else if self.saved.is_some() {
            "Review draft"
        } else {
            "Draft follow-up"
        }
    }
}

pub(super) fn checkpoint(moment: Moment) -> &'static str {
    match moment {
        Moment::Request => "Request sent",
        Moment::Revoked => "Access revoked",
        Moment::Verified => "Exit verified",
    }
}

pub(super) fn describe(case: Scenario, moment: Moment) -> &'static str {
    match moment {
        Moment::Request => {
            "Both processes started. The host sent a stop request. Neither exit has been confirmed."
        }
        Moment::Revoked if case == Scenario::Disconnect => {
            "The connection dropped and the parent exited. Revoked access blocked a forced stop."
        }
        Moment::Revoked => {
            "The parent acknowledged the request and exited. Revoked access blocked a forced stop."
        }
        Moment::Verified => {
            "With fresh permission, the host stopped the child. A separate check verified both exits."
        }
    }
}

// Only fixed observations can enter this text. A draft, simulated revision and
// proposed display rule are deliberately absent from the inputs.
fn brief(case: Scenario, moment: Moment) -> String {
    let test = match case {
        Scenario::Acknowledgment => "acknowledgment",
        Scenario::Disconnect => "disconnect",
    };
    let name = checkpoint(moment);
    let lines = match moment {
        Moment::Request => "434–441",
        Moment::Revoked => "442–456",
        Moment::Verified => "458–465",
    };
    let note = describe(case, moment);
    format!(
        "Mythic · Agent cancellation · #63\n{name} — {note}\n\nIntroduced \
                {INTRODUCED}\nTested \
                {TESTED}\ncrates/mythic-revocation/tests/revocation.rs · \
                {test}_does_not_prove_the_child_stopped · lines \
                {lines}\n{RUN}\n\n18 passed on macOS 27.3.1 arm64, Rust 1.100.1. \
                Run with previously cached dependencies and local Git.\nScope: \
                controlled helper processes only. Provider behavior and user \
                benefit remain unknown."
    )
}

fn goto(file: File, line: usize) -> Action {
    Action::Go(Source { file, line })
}

impl FoundationView {
    pub(super) fn focus_new_input(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.input = cx.focus_handle().tab_stop(true);
        self.input.focus(w, cx);
    }

    pub(super) fn open(&mut self, panel: Panel, w: &mut Window, cx: &mut Context<Self>) {
        self.previous = w.focused(cx).map(|focus| self.review.run.bookmark(focus));
        self.panel = Some(panel);
        self.original = false;
        self.field = match panel {
            Panel::Draft => {
                self.draft.rule.get_or_insert(self.early);
                self.draft
                    .working
                    .take()
                    .unwrap_or_else(|| Field::new(self.draft.baseline().to_owned()))
            }
            Panel::Brief => Field::new(brief(self.case(), self.moment())),
            _ => Field::default(),
        };
        if panel == Panel::Palette {
            self.filter();
        }
        if matches!(panel, Panel::Draft | Panel::Brief | Panel::Palette) {
            self.focus_new_input(w, cx);
        } else {
            self.dismiss.focus(w, cx);
        }
    }

    pub(super) fn close(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.panel.take() == Some(Panel::Draft) {
            let draft = std::mem::take(&mut self.field).suspend();
            if draft.text != self.draft.baseline() || self.draft.saved.is_some() {
                self.draft.working = Some(draft);
            } else {
                self.draft.rule = None;
            }
        }
        self.field = Field::default();
        self.lookup = None;
        if self.edited() {
            self.review
                .run
                .advance(Revision::Simulated, Support::Removed);
        }
        if let Some(caller) = self
            .previous
            .take()
            .and_then(|point| self.review.run.resume(point))
            .filter(|focus| focus.is_rendered(w))
        {
            caller.focus(w, cx);
        } else {
            self.lost_caller = true;
            self.focus_source(w, cx);
        }
    }

    pub(super) fn filter(&mut self) {
        self.choice = 0;
        self.menu_scroll.set_offset(Default::default());
        let raw = self.field.text.trim().to_lowercase();
        let (symbols, commands, needle) = match raw.as_bytes().first() {
            Some(b'@') => (true, false, raw[1..].trim()),
            Some(b'>') => (false, true, raw[1..].trim()),
            _ => (true, true, raw.as_str()),
        };
        self.options.clear();
        let local = if self.review.output {
            File::Test
        } else {
            self.review.source.file
        };
        if symbols
            && commands
            && let Some((file, n)) = needle.split_once(':').or_else(|| {
                (!needle.is_empty() && needle.bytes().all(|b| b.is_ascii_digit()))
                    .then_some(("", needle))
            })
        {
            let file = match file {
                "lib" | "lib.rs" => File::Gate,
                "revocation" | "revocation.rs" => File::Test,
                "" => local,
                _ => return,
            };
            if let Ok(line) = n.parse::<usize>()
                && (1..=self.book.lines(file).len()).contains(&line)
            {
                self.options.push(OptionRow {
                    name: format!("Go to line {line}"),
                    hint: if file == File::Test {
                        "revocation.rs"
                    } else {
                        "lib.rs"
                    }
                    .into(),
                    action: goto(file, line),
                });
            }
            return;
        }
        let actions = [
            (
                "Show matching assertion",
                "revocation.rs",
                goto(File::Test, self.moment().line(File::Test)),
            ),
            (
                "Inspect exit verification",
                "Gate::observe",
                goto(File::Gate, 376),
            ),
            (
                "Inspect escalation permission",
                "Gate::check",
                goto(File::Gate, 276),
            ),
            (
                "Inspect current scenario",
                "test",
                goto(
                    File::Test,
                    if self.case() == Scenario::Disconnect {
                        474
                    } else {
                        469
                    },
                ),
            ),
            ("Inspect task isolation", "test", goto(File::Test, 411)),
            ("View test output", "18 passed", Action::Output),
            (
                if self.review.pinned {
                    "Follow selection"
                } else {
                    "Pin source position"
                },
                "source",
                Action::Pin,
            ),
            ("Toggle sidebar", "Layout", Action::Explorer),
            ("Toggle inspector", "Layout", Action::Inspect),
            ("Toggle line wrap", "Source", Action::Wrap),
            ("Toggle high contrast", "Appearance", Action::Contrast),
            ("Keyboard shortcuts", "Help", Action::Open(Panel::Keys)),
            ("Toggle full editor", "layout", Action::Expand),
            (
                if self.edited() {
                    "Review simulated edit"
                } else {
                    "Simulate incoming edit"
                },
                "revision",
                Action::Edit,
            ),
            ("Draft follow-up", "local", Action::Open(Panel::Draft)),
            ("View evidence", "Recording", Action::Open(Panel::Brief)),
        ];
        let mut add = |name: &str, hint: String, action| {
            if self.options.len() < 100
                && (name.to_lowercase().contains(needle) || hint.to_lowercase().contains(needle))
            {
                self.options.push(OptionRow {
                    name: name.to_owned(),
                    hint,
                    action,
                });
            }
        };
        if symbols && commands {
            add("revocation.rs", "tests".into(), Action::Follow(File::Test));
            add("lib.rs", "src".into(), Action::Follow(File::Gate));
        }
        if commands {
            for (name, hint, action) in actions {
                if !self.review.output || !matches!(action, Action::Pin | Action::Wrap) {
                    add(name, hint.into(), action);
                }
            }
        }
        if !symbols {
            return;
        }
        for &(name, s) in &self.book.symbols {
            let file = if s.file == File::Gate {
                "lib"
            } else {
                "revocation"
            };
            add(name, format!("{file}.rs:{}", s.line), Action::Go(s));
        }
    }

    fn palette(&self, cx: &Context<Self>) -> Div {
        let options = column()
            .id("options")
            .role(Role::ListBox)
            .overflow_y_scroll()
            .track_scroll(&self.menu_scroll)
            .max_h(px(280.))
            .children(self.options.iter().enumerate().map(|(i, option)| {
                let action = option.action;
                row()
                    .id(("option", i))
                    .role(Role::ListBoxOption)
                    .aria_label(format!("{} {}", option.name, option.hint))
                    .aria_selected(i == self.choice)
                    .cursor_pointer()
                    .flex_none()
                    .h(px(31.))
                    .px(px(8.))
                    .rounded_sm()
                    .gap(px(10.))
                    .when(self.choice == i, |d| d.bg(rgb(SELECTED)))
                    .hover(|s| s.bg(rgb(HOVER)))
                    .child(
                        if matches!(action, Action::Go(_) | Action::Follow(_)) {
                            Icon::Braces
                        } else {
                            Icon::Right
                        }
                        .draw(),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(option.name.clone()),
                    )
                    .child(
                        label(option.hint.clone())
                            .font_family(MONO)
                            .text_size(px(11.)),
                    )
                    .on_click(cx.listener(move |view, _, w, cx| {
                        if view.panel == Some(Panel::Palette) {
                            view.close(w, cx);
                            view.act(action, w, cx);
                        }
                    }))
            }));
        column()
            .gap(px(6.))
            .when(self.field.limit_hit, |d| {
                d.child(feedback(
                    "search-limit",
                    "Search exceeds 100 UTF-16 units. Shorten the text.",
                    true,
                ))
            })
            .when(self.options.is_empty(), |d| {
                let file = if self.review.output {
                    File::Test
                } else {
                    self.review.source.file
                };
                let end = self.book.lines(file).len();
                let message = match self.field.text.trim() {
                    ":" => format!(
                        "Enter a line in {} (1–{end}).",
                        if file == File::Test {
                            "revocation.rs"
                        } else {
                            "lib.rs"
                        }
                    ),
                    query if query.starts_with(':') => format!("Line out of range. Enter 1–{end}."),
                    _ => "No results. Try lib.rs:376 or isolation.".to_string(),
                };
                d.child(feedback("no-matches", message, true).p(px(12.)))
            })
            .child(options)
            .child(
                row()
                    .flex_wrap()
                    .gap(px(4.))
                    .border_t_1()
                    .border_color(self.edge())
                    .pt(px(6.))
                    .child(button("find-line", ":  Line", Action::Find(":"), cx))
                    .child(button("find-symbol", "@  Symbol", Action::Find("@"), cx))
                    .child(
                        button("find-command", ">  Command", Action::Find(">"), cx)
                            .track_focus(&self.last),
                    )
                    .child(div().flex_1())
                    .child(label("↑ ↓  Navigate    ↵  Open")),
            )
    }

    fn change(&self, cx: &Context<Self>) -> Div {
        let status = self.review.run.current().1;
        let mut d = column().gap(px(10.))
            .child(label("45dfad2  →  Simulated edit").font_family(MONO))
            .child(heading("The exit check is missing"))
            .child("The simulated edit removes the branch that verifies the whole process tree has exited. No matching test exists. The current outcome is unknown.")
            .child(label("Recorded at 45dfad2 · src/lib.rs"))
            .child(code(self.book.excerpt(File::Gate, 376..378)));
        d = match status {
            Support::Pending => d.child(feedback(
                "lookup-status",
                "Looking up the edited function…",
                false,
            )),
            Support::Unavailable if self.original => d
                .child(label("Original · 45dfad2"))
                .child(code(self.book.excerpt(File::Gate, 367..381))),
            Support::Unavailable => d
                .child(feedback(
                    "lookup-status",
                    "The edited file is unavailable in this replay. You can inspect \
                the recorded function at 45dfad2.",
                    true,
                ))
                .child(
                    button("original", "Read original function", Action::Original, cx)
                        .text_color(rgb(BLUE))
                        .child(Icon::Right.draw()),
                ),
            _ => d.child(
                button("lookup", "Inspect enclosing function", Action::Lookup, cx)
                    .text_color(rgb(BLUE))
                    .child(Icon::Right.draw()),
            ),
        };
        d.child(
            row()
                .gap(px(7.))
                .flex_wrap()
                .justify_between()
                .child(
                    button("reset", "Clear simulation", Action::Reset, cx)
                        .border_color(self.edge()),
                )
                .child(
                    primary("return", "Return to selection", Action::Return, cx)
                        .track_focus(&self.last),
                ),
        )
    }

    fn draft_panel(&self, body: Div, cx: &Context<Self>) -> Div {
        let status = if self.field.limit_hit {
            "Edit exceeds 1,200 UTF-16 units. Your draft is unchanged."
        } else if self.field.text.trim().is_empty() {
            "Enter a follow-up to keep it."
        } else if self.field.text != self.draft.baseline() {
            "Edited"
        } else if self.draft.saved.is_some() {
            "Kept in this session"
        } else {
            "Proposed text"
        };
        let keep = if self.draft.can_keep(&self.field) {
            primary("keep", "Keep draft", Action::Keep, cx).track_focus(&self.last)
        } else {
            disabled("keep", "Keep draft").h(px(31.)).px(px(11.))
        };
        let revert = if self.draft.can_revert(&self.field) {
            button("revert", "Revert edits", Action::Revert, cx).track_focus(&self.revert)
        } else {
            disabled("revert", "Revert edits")
        }
        .border_color(self.edge());
        body.child(heading(if self.draft.rule == Some(true) {
            "Based on parent exit · 45dfad2"
        } else {
            "Based on verified exit · 45dfad2"
        }))
        .when(self.draft.rule != Some(self.early), |d| {
            d.child(
                feedback(
                    "draft-origin",
                    "The preview changed. Your original draft is preserved.",
                    false,
                )
                .bg(rgb(BASE))
                .p(px(6.)),
            )
        })
        .child(self.input_box("Follow-up draft", 149., cx))
        .child(
            row()
                .justify_between()
                .flex_wrap()
                .child(feedback("draft-status", status, self.field.limit_hit))
                .child(
                    label(format!(
                        "{} / 1,200 UTF-16",
                        self.field.text.encode_utf16().count()
                    ))
                    .font_family(MONO),
                ),
        )
        .child(label(
            "Kept in memory until this window closes. No agent will start.",
        ))
        .child(row().justify_between().child(revert).child(keep))
    }

    pub(super) fn dialog(&self, panel: Panel, cx: &Context<Self>) -> Div {
        let title = match panel {
            Panel::Palette => "Jump to file or command",
            Panel::Keys => "Keyboard shortcuts",
            Panel::Brief => "Recorded evidence",
            Panel::Draft => "Draft follow-up",
            Panel::Checks => "Recorded test run",
            Panel::Isolation => "Task isolation",
            Panel::Change => "Review simulated edit",
        };
        let body = column()
            .gap(px(12.))
            .text_size(px(13.))
            .line_height(px(20.));
        let content = match panel {
            Panel::Palette => self.palette(cx),
            Panel::Keys => body.children([
                ("Jump to file or command", FIND),
                ("Go to line", if cfg!(target_os = "macos") {"⌃ G or :"} else {"Ctrl G or :"}),
                ("Find a symbol","@"), ("Run a command",">"),
                ("Switch panes","F6"), ("Step through replay","←  →"),("Move in source","↑  ↓"),
                ("Back or forward",if cfg!(target_os = "macos") {"⌥ ← / →"} else {"Alt ← / →"}),
                ("Dismiss or return","Esc")
            ].into_iter().map(|(name,shortcut)|row().justify_between().child(name)
                .child(label(shortcut).bg(rgb(BASE)).rounded_sm().px(px(6.))))),
            Panel::Change => self.change(cx),
            Panel::Draft => self.draft_panel(body, cx),
            Panel::Brief => body
                .child(
                    "Review the exact text below. Only the recorded test and selected \
                checkpoint are included. The UI preview, local draft and \
                simulated edit stay private. Nothing is sent.",
                )
                .child(self.input_box("Recorded evidence", 216., cx))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(12.))
                        .child(
                            button("select", "Select text", Action::SelectText, cx).border_color(self.edge())
                                .track_focus(&self.last),
                        )
                        .child(label(if cfg!(target_os = "macos") {
                            "Press ⌘C to copy."
                        } else {
                            "Press Ctrl+C to copy."
                        })),
                ),
            Panel::Checks => body
                .child(heading("18 passed · 0 failed"))
                .child(label("macOS arm64 · Rust 1.100.1 · 4.28 seconds"))
                .child("This replay uses two saved Rust files and the results of a local run with controlled helper processes and disposable Git repositories. The timeline illustrates the assertions. No tests are running now. The labels are proposals.")
                .child(code(format!("Introduced {INTRODUCED}\nTested     {TESTED}")))
                .child(code(RUN.to_owned()))
                .child(button("show-output","Inspect test output",Action::Output,cx).border_color(self.edge()).child(Icon::Right.draw()).track_focus(&self.last)),
            Panel::Isolation => body
                .child(heading("The unrelated task kept running"))
                .child("After one process group stopped, both members of a second group were still present. The second group had no stop request.")
                .child(label("tests/revocation.rs · 45dfad2"))
                .child(code(self.book.excerpt(File::Test,403..414)))
                .child(button("isolation-line","Open line 411",goto(File::Test,411),cx).border_color(self.edge()).child(Icon::Right.draw()).track_focus(&self.last)),
        };
        row()
            .absolute()
            .inset_0()
            .justify_center()
            .bg(gpui::rgba(0x1b1b1b44))
            .occlude()
            .child(
                column()
                    .id("dialog")
                    .role(Role::Dialog)
                    .a11y_synthetic_children(|tree| tree.parent_node().set_modal())
                    .aria_label(title)
                    .tab_group()
                    .w(px(604.))
                    .max_w(gpui::relative(0.94))
                    .max_h(gpui::relative(0.94))
                    .bg(rgb(PAPER))
                    .border_1()
                    .border_color(self.edge())
                    .rounded_lg()
                    .shadow_lg()
                    .child(
                        row()
                            .justify_between()
                            .px(px(16.))
                            .py(px(if panel == Panel::Palette { 3. } else { 8. }))
                            .border_b_1()
                            .border_color(self.edge())
                            .when(panel != Panel::Palette, |d| d.child(heading(title)))
                            .when(panel == Panel::Palette, |d| {
                                d.gap(px(7.)).child(Icon::Search.draw()).child(
                                    div().flex_1().min_w_0().child(self.input_box(
                                        "Find files, symbols, commands or a line…",
                                        40.,
                                        cx,
                                    )),
                                )
                            })
                            .child(
                                workspace::tool(
                                    "dismiss",
                                    "Close and return",
                                    Icon::X,
                                    Action::Close,
                                    cx,
                                )
                                .track_focus(&self.dismiss),
                            ),
                    )
                    .when(
                        self.edited() && !matches!(panel, Panel::Change | Panel::Palette),
                        |d| {
                            d.child(
                                label("Viewing 45dfad2 · Current edit has no matching test run.")
                                    .px(px(14.))
                                    .text_color(self.secondary()),
                            )
                        },
                    )
                    .child(
                        div()
                            .id("body")
                            .overflow_y_scroll()
                            .p(px(if panel == Panel::Palette { 5. } else { 16. }))
                            .child(content),
                    ),
            )
    }
}

pub(super) fn feedback(
    id: &'static str,
    message: impl Into<gpui::SharedString>,
    error: bool,
) -> Stateful<Div> {
    let message = message.into();
    let live = if error {
        gpui::accesskit::Live::Assertive
    } else {
        gpui::accesskit::Live::Polite
    };
    label(message.clone())
        .id(id)
        .role(if error { Role::Alert } else { Role::Status })
        .aria_label(message)
        .a11y_synthetic_children(move |tree| tree.parent_node().set_live(live))
        .when(error, |d| d.text_color(rgb(0x92340c)))
}

fn disabled(id: &'static str, name: &'static str) -> Stateful<Div> {
    unavailable(id, name)
        .border_1()
        .border_color(rgb(LINE))
        .rounded_md()
        .bg(rgb(BASE))
        .px(px(7.))
        .h(px(26.))
        .text_size(px(12.))
        .text_color(rgb(DIM))
        .child(name)
}

fn code(text: String) -> Div {
    div()
        .font_family(MONO)
        .text_size(px(12.))
        .line_height(px(19.))
        .p(px(10.))
        .bg(rgb(BASE))
        .rounded_md()
        .child(text)
}
fn heading(text: &'static str) -> Stateful<Div> {
    div()
        .id(text)
        .role(Role::Heading)
        .aria_label(text)
        .aria_level(2)
        .font_weight(EMPHASIS)
        .text_size(px(15.))
        .child(text)
}
fn primary(
    id: &'static str,
    name: &'static str,
    action: Action,
    cx: &Context<FoundationView>,
) -> Stateful<Div> {
    primary_control(id, name, action, cx)
        .px(px(11.))
        .h(px(31.))
        .rounded_md()
        .child(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_draft_cannot_be_kept_but_can_be_reverted() {
        let draft = Draft::default();
        let field = Field::new(" \n\t".into());
        assert!(!draft.can_keep(&field));
        assert!(draft.can_revert(&field));
    }

    #[test]
    fn kept_draft_is_the_new_revert_target() {
        let draft = Draft {
            saved: Some("window-local".into()),
            ..Default::default()
        };
        let field = Field::new(draft.baseline().to_owned());
        assert_eq!(field.text, "window-local");
        assert!(!draft.can_keep(&field));
        assert!(!draft.can_revert(&field));
    }

    #[test]
    fn brief_links_only_the_selected_recording() {
        let text = brief(Scenario::Disconnect, Moment::Revoked);
        assert!(text.contains("disconnect_does_not_prove_the_child_stopped · lines 442–456"));
        assert!(text.contains(TESTED) && text.contains(INTRODUCED));
        assert!(!text.contains("Stop unconfirmed"));
    }
}
