// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use super::*;
use view::{Ui, bold, prose, symbol};

impl Ui<'_> {
    fn results(&self, pins: bool) -> Stateful<Div> {
        let a = self.a;
        let mut list = column()
            .id("results")
            .overflow_y_scroll()
            .track_scroll(&a.list)
            .role(Role::Group)
            .aria_label(if pins { "Versions to pin" } else { "Matches" })
            .bg(rgb(PAPER))
            .rounded_md()
            .border_1()
            .border_color(self.v.edge())
            .p(px(4.))
            .max_h(px((self.height - 220.).clamp(80., 295.)));
        for (n, &item) in a.rows.iter().enumerate() {
            let current = a.cursor == n;
            let id = version(item);
            let line = if pins {
                let checked = a.pins.contains(&item);
                let name = a.title(item);
                self.button(
                    format!("pick-{id}"),
                    format!("{name} · {id}"),
                    Cmd::Toggle(item),
                )
                .role(Role::CheckBox)
                .aria_toggled(checked.into())
                .h_auto()
                .min_h(px(31.))
                .whitespace_normal()
                .child(if checked {
                    Icon::Check.draw()
                } else {
                    symbol(Icon::Circle)
                })
                .child(div().flex_1().child(name))
                .child(label(id).font_family(MONO).text_size(px(11.)))
                .when(current, |d| d.track_focus(&a.picker))
            } else {
                self.jump("result", item).when(current, |d| {
                    d.track_focus(&self.v.last)
                        .bg(rgb(0xeaf0ff))
                        .aria_selected(true)
                })
            };
            list = list.child(line.tab_stop(current));
        }
        list.when(a.rows.is_empty(), |d| {
            d.child(
                panels::feedback(
                    "empty",
                    "No matches. Try a file name or a word like Spool.",
                    false,
                )
                .p(px(8.)),
            )
        })
    }

    fn actions(&self, name: impl Into<gpui::SharedString>) -> Div {
        let ready = self.a.can_submit(&self.v.field);
        row()
            .justify_end()
            .gap(px(8.))
            .mt(px(5.))
            .flex_none()
            .when(self.a.dialog == Some(Dialog::Pins), |d| {
                d.child(label(format!("{} selected", self.a.pins.len())).flex_1())
            })
            .child(
                self.action("cancel", "Cancel", Cmd::Dismiss, false)
                    .min_w(px(72.))
                    .when(!ready || self.a.dialog == Some(Dialog::Accept), |d| {
                        d.track_focus(&self.v.revert)
                    }),
            )
            .child(
                self.action("save", name, ready.then_some(Cmd::Submit), true)
                    .min_w(px(72.))
                    .when(ready, |d| d.track_focus(&self.v.last)),
            )
    }

    fn changes(&self) -> Div {
        let a = self.a;
        let pick = |name: &'static str, cmd: Cmd, ic: Icon| {
            self.button(name, name, cmd)
                .h(px(38.))
                .child(symbol(ic))
                .child(div().flex_1().child(name))
                .child(symbol(Icon::Next))
        };
        let first = if a.map.contains(Item::Incoming) {
            pick(
                "Read the new suggestion",
                Cmd::Show(Item::Incoming),
                Icon::Branch,
            )
        } else {
            pick(
                "Have an agent suggest Gateway",
                Cmd::Change(Change::Competitor),
                Icon::Branch,
            )
        };
        column().child("See what happens when a file moves or an agent disagrees. These changes only affect the preview.")
            .child(first.mt(px(8.)).track_focus(&a.picker))
            .child(pick("Rename queue.h to jobs.h",Cmd::Change(Change::Files(Files::Renamed)),Icon::Code))
            .child(pick("Remove access to the code",Cmd::Change(Change::Files(Files::Denied)),Icon::Lock))
            .child(pick("Restore the original files and access",Cmd::Change(Change::Files(Files::Original)),Icon::Refresh).track_focus(&self.v.last))
    }

    fn suggest(&self) -> Div {
        let a = self.a;
        let i = a.map.selected();
        let choice = a.owner.map_or("Choose a component", owner_name);
        let mut select = column()
            .flex_none()
            .rounded_md()
            .border_1()
            .border_color(self.v.edge())
            .bg(rgb(PAPER))
            .child(
                self.button(
                    "owner",
                    format!("Where do you think the jobs wait? {choice}"),
                    Cmd::OwnerMenu,
                )
                .h(px(31.))
                .aria_expanded(a.choosing)
                .track_focus(&a.picker)
                .child(div().flex_1().child(choice))
                .child(symbol(Icon::Down)),
            );
        if a.choosing {
            select = select.children(a.owners().map(|o| {
                self.button(owner_name(o), owner_name(o), Cmd::Owner(o))
                    .justify_start()
                    .child(owner_name(o))
            }));
        }
        let hint =
            "You can review your suggestion before using it. The original answer stays available.";
        column()
            .gap(px(7.))
            .flex_none()
            .child(prose(
                "reviewing",
                format!("You’re reviewing the answer {} ({}).", a.who(i), version(i)),
            ))
            .child(bold("Where do you think the jobs wait?").mt(px(6.)))
            .child(select)
            .child(bold("What makes you think so?").mt(px(5.)))
            .child(self.v.input_box(
                "Point to the code, a test or a review.",
                if self.height < 450. { 48. } else { 86. },
                self.cx,
            ))
            .child(prose("hint", hint).text_color(self.v.secondary()))
            .child(self.actions("Save suggestion"))
    }

    pub(super) fn dialog(&self, dialog: Dialog) -> Div {
        let a = self.a;
        let i = a.map.selected();
        let who = a.who(i);
        let pinned = !a.map.pins().is_empty();
        let body = column().gap(px(10.)).flex_none();
        let (title, body) = match dialog {
            Dialog::Search => (
                "Search the map and files".to_owned(),
                body.child("Search by topic, file or record number")
                    .child(self.v.input_box("Try Spool, queue.h or 23", 41., self.cx))
                    .child(self.results(false)),
            ),
            Dialog::Pins => {
                let save = if !pinned {
                    "Pin"
                } else if a.pins.is_empty() {
                    "Unpin all"
                } else {
                    "Done"
                };
                (
                    if pinned {
                        "Edit pinned items"
                    } else {
                        "Pin to the map"
                    }
                    .to_owned(),
                    body.child(
                        "Choose what to keep on the map. Closing this window clears your pins.",
                    )
                    .child(self.results(true))
                    .child(self.actions(save)),
                )
            }
            Dialog::Rename => (
                "Rename pinned items".to_owned(),
                body.child("List name")
                    .child(self.v.input_box("Pinned", 41., self.cx))
                    .child(self.actions("Rename")),
            ),
            Dialog::Suggest => ("Suggest a correction".to_owned(), self.suggest()),
            Dialog::Changes => ("Try a change".to_owned(), self.changes()),
            Dialog::Accept => {
                let old = a.who(a.map.active());
                let change = if old == who {
                    format!(
                        "You’ve already selected {who}. This changes which explanation you use."
                    )
                } else {
                    format!("Your answer will change from {old} to {who}.")
                };
                (
                    format!("Use {who} in this preview?"),
                    body.child(prose(
                        "consequence",
                        format!("{change} The diagram and original review stay as they are."),
                    ))
                    .child(prose(
                        "local",
                        "This won’t run code, edit files or change permissions.",
                    ))
                    .child(self.actions(format!("Use {who}"))),
                )
            }
            Dialog::Keys => (
                "Keyboard shortcuts".to_owned(),
                body.child("Use Tab between controls and the arrow keys in a list.")
                    .children(
                        [
                            (
                                "Search",
                                if cfg!(target_os = "macos") {
                                    "⌘ K"
                                } else {
                                    "Ctrl K"
                                },
                            ),
                            ("Switch panes", "F6"),
                            ("Back or forward", "Alt ← / →"),
                            ("Compare answers", "↑ / ↓"),
                            ("Open focused item", "Enter"),
                            ("Close or return to map", "Esc"),
                        ]
                        .map(|(action, key)| {
                            row()
                                .justify_between()
                                .child(action)
                                .child(label(key).font_family(MONO))
                        }),
                    )
                    .child(
                        self.button("contrast", "High contrast", Cmd::Contrast)
                            .aria_toggled(self.v.high_contrast.into())
                            .child(symbol(if self.v.high_contrast {
                                Icon::Check
                            } else {
                                Icon::Circle
                            }))
                            .child("High contrast")
                            .track_focus(&self.v.last),
                    ),
            ),
        };
        let mut content = column()
            .id("sheet-content")
            .overflow_y_scroll()
            .track_scroll(&a.sheet)
            .p(px(16.))
            .gap(px(9.))
            .min_h_0()
            .child(
                row()
                    .flex_none()
                    .justify_between()
                    .child(bold(title.clone()).text_size(px(14.)))
                    .child(
                        self.button("close", "Close", Cmd::Dismiss)
                            .track_focus(&self.v.dismiss)
                            .child(symbol(Icon::X)),
                    ),
            )
            .child(body);
        if self.v.field.limit_hit {
            content = content.child(panels::feedback(
                "limit",
                format!(
                    "That won’t fit. The limit is {} characters.",
                    a.input_limit()
                ),
                true,
            ));
        } else if a.error
            || !model::valid_text(
                &self.v.field.text,
                a.input_limit(),
                dialog == Dialog::Suggest,
            )
        {
            content = content.child(panels::feedback(
                "invalid",
                "Check your text or reopen this dialog to try again.",
                true,
            ));
        }
        row()
            .absolute()
            .inset_0()
            .justify_center()
            .bg(gpui::rgba(0x1b1b1b33))
            .occlude()
            .child(
                column()
                    .id("sheet")
                    .role(Role::Dialog)
                    .aria_label(title)
                    .tab_group()
                    .a11y_synthetic_children(|t| t.parent_node().set_modal())
                    .w(px(416.))
                    .max_w(gpui::relative(0.94))
                    .max_h(gpui::relative(0.94))
                    .rounded_lg()
                    .shadow_lg()
                    .border_1()
                    .border_color(self.v.edge())
                    .bg(rgb(0xf8f8fa))
                    .child(content),
            )
    }
}
