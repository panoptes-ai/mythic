// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use super::*;
use gpui::{anchored, deferred, point};

pub(super) struct OptionRow {
    name: &'static str,
    hint: String,
    pub(super) act: Act,
}

impl Menu {
    pub(super) fn options(self, data: &Sample, review: Option<&Review>) -> Vec<OptionRow> {
        let entry = |name, hint, act| OptionRow { name, hint, act };
        match self {
            Self::Changes => [
                ProductChange::Retry,
                ProductChange::Display,
                ProductChange::Rename,
            ]
            .into_iter()
            .map(|c| entry(c.title(), c.record().to_string(), Act::Change(c)))
            .collect(),
            Self::Branches => vec![
                entry(
                    "retry",
                    "Working".into(),
                    Act::Compare(Action::Switch(model::freshness::Branch::Retry)),
                ),
                entry(
                    "keep-time",
                    "Working".into(),
                    Act::Compare(Action::Switch(model::freshness::Branch::KeepTime)),
                ),
            ],
            Self::Replay => vec![
                entry(
                    "Finish analysis",
                    "retry".into(),
                    Act::Compare(Action::Finish),
                ),
                entry("Edit again", "retry r5".into(), Act::Compare(Action::Edit)),
                entry("Missing events", "Gap".into(), Act::Compare(Action::Gap)),
                entry(
                    "No changes",
                    "Held only".into(),
                    Act::Compare(Action::Empty),
                ),
                entry("Loading", "Replay".into(), Act::Compare(Action::Load)),
                entry("Revoke access", "Denied".into(), Act::Revoke),
                entry(
                    "Reset sample",
                    "Comparison".into(),
                    Act::Compare(Action::Reset),
                ),
            ]
            .into_iter()
            .filter(|row| match row.act {
                Act::Compare(action) => review.is_some_and(|r| r.available(action)),
                _ => true,
            })
            .collect(),
            Self::Cases => vec![
                entry(
                    "Show both expiry proposals",
                    "Conflict".into(),
                    Act::Show(Selection::Linked(DAY)),
                ),
                entry(
                    "Open an unexplained change",
                    "Unknown".into(),
                    Act::Show(Selection::Unknown),
                ),
                entry("Revoke sample access", "Denied".into(), Act::Revoke),
                entry("Reload the sample", "Keep edits".into(), Act::Check),
            ],
            Self::Pins => data
                .pins()
                .iter()
                .map(|l| {
                    let s = l.decision().statement();
                    entry(
                        s.title,
                        s.record.to_string(),
                        Act::Show(Selection::Linked(*l)),
                    )
                })
                .collect(),
            Self::Relation => [Relation::Supports, Relation::Related, Relation::Contradicts]
                .into_iter()
                .map(|r| entry(relation(r), String::new(), Act::Choose(r)))
                .collect(),
            Self::Keys => vec![],
        }
    }
}

struct Tip(&'static str);

impl Render for Tip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        tip(self.0)
    }
}

fn tip(text: &'static str) -> Div {
    div()
        .rounded_md()
        .bg(rgb(TEXT))
        .text_color(rgb(PAPER))
        .px(px(8.))
        .py(px(4.))
        .whitespace_nowrap()
        .text_size(px(11.))
        .child(text)
}

impl Page<'_> {
    pub(super) fn ghost(
        &self,
        id: &'static str,
        name: &'static str,
        act: Act,
        i: Icon,
        enabled: bool,
    ) -> Stateful<Div> {
        let mut glyph = icon(i);
        if act == Act::Step(false) {
            glyph = glyph.with_transformation(gpui::Transformation::rotate(gpui::radians(
                std::f32::consts::PI,
            )));
        }
        if !enabled {
            glyph = glyph.text_color(rgb(DISABLED));
        }
        let b = self
            .ui
            .button(id, name, enabled.then_some(Cmd::Link(act)))
            .size(px(25.))
            .px_0()
            .child(glyph);
        let Some(h) = self.trace.ghost_focus(act).filter(|_| enabled) else {
            return b;
        };
        let show = h.is_focused(self.window)
            && self.window.last_input_was_keyboard()
            && self.trace.menu.is_none();
        b.track_focus(h)
            .relative()
            .when(show, |b| {
                b.child(deferred(
                    anchored()
                        .snap_to_window_with_margin(px(4.))
                        .offset(point(
                            px(0.),
                            px(if act == Act::Menu(Menu::Keys) {
                                -27.
                            } else {
                                23.
                            }),
                        ))
                        .child(tip(name)),
                ))
            })
            .when(!show, |b| {
                b.tooltip(move |_, cx| cx.new(|_| Tip(name)).into())
            })
    }

    pub(super) fn menu(&self, kind: Menu, trigger: Stateful<Div>) -> Div {
        let t = self.trace;
        let expanded = t.menu == Some(kind);
        let holder = div()
            .relative()
            .flex_none()
            .child(trigger.aria_expanded(expanded));
        if !expanded {
            return holder;
        }
        let options = kind.options(self.data, t.comparison());
        let title = match kind {
            Menu::Keys => "Keyboard shortcuts",
            Menu::Pins => "Pinned decisions",
            Menu::Cases | Menu::Replay => "Try a change",
            Menu::Branches => "Compare with main r2",
            Menu::Changes => "Changes",
            Menu::Relation => "Link to change",
        };
        let mut popup = column()
            .id("link-menu")
            .role(Role::Group)
            .aria_label(options.get(t.cursor).map_or_else(
                || gpui::SharedString::from(title),
                |choice| {
                    gpui::SharedString::from(format!("{title}, {} {}", choice.name, choice.hint))
                },
            ))
            .track_focus(&t.picker)
            .text_color(rgb(TEXT))
            .text_size(px(12.))
            .bg(rgb(PAPER))
            .border_1()
            .border_color(rgb(LINE))
            .rounded_md()
            .shadow_md()
            .p(px(5.))
            .w(px(306.))
            .max_w(self.window.viewport_size().width - px(10.))
            .max_h(self.window.viewport_size().height - px(44.))
            .overflow_y_scroll()
            .occlude()
            .child(bold(title).p(px(6.)))
            .on_mouse_down_out(self.ui.cx.listener(move |v, _, w, cx| {
                if v.architecture
                    .as_deref()
                    .and_then(State::trace)
                    .is_some_and(|t| t.menu == Some(kind))
                {
                    v.link_action(Act::Dismiss, w, cx);
                }
            }));
        if kind == Menu::Keys {
            let shortcuts = "↑ ↓     Inspect decisions\n← →   Collapse or expand a row\nP         Pin or unpin\nE         Edit the link\n⌘ / Ctrl + Enter     Save link\nF6       Switch panes\nAlt ← →   Back and forward\nEsc     Close or return";
            popup = popup.child(prose("link-keys", shortcuts).p(px(6.)));
        } else if options.is_empty() {
            popup = popup.child(
                prose(
                    "no-pins",
                    "Pin a decision from the inspector to return to its exact revision.",
                )
                .p(px(6.)),
            );
        } else {
            popup = popup.children(options.into_iter().enumerate().map(|(n, r)| {
                self.ui
                    .button(
                        ("link-option", n),
                        format!("{} {}", r.name, r.hint),
                        Cmd::Link(r.act),
                    )
                    .tab_stop(false)
                    .justify_start()
                    .h(px(32.))
                    .when(n == t.cursor, |b| b.bg(rgb(SELECTED)))
                    .child(div().flex_1().truncate().child(r.name))
                    .child(small(r.hint))
            }));
        }
        let bottom = matches!(kind, Menu::Keys | Menu::Pins);
        let offset = if bottom { -30. } else { 3. };
        let anchor = if bottom {
            gpui::Anchor::BottomLeft
        } else {
            gpui::Anchor::TopLeft
        };
        holder.child(deferred(
            anchored()
                .anchor(anchor)
                .offset(point(px(0.), px(offset)))
                .snap_to_window_with_margin(px(5.))
                .child(popup),
        ))
    }
}
