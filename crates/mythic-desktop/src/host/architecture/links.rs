// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Window-local route nested in the expiry inspector. The underlying map,
//! its back stack, scroll handles and selection stay in place.
mod compare;
mod inspector;
mod layout;
mod menus;

use super::*;
use compare::{Action, Review};
use model::links::{
    Adoption, DAY, Decision, Evidence, Link, Links, ProductChange, Relation, Sample, Selection,
    WEEK,
};
use std::collections::VecDeque;
use view::{Ui, bold, prose, symbol};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    Example,
    Evidence,
    Source,
    History,
    Conflict,
    Changes,
    Architecture,
    Policy,
    Event,
    ComparisonSource,
    Impact,
    ComparisonHistory,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Menu {
    Changes,
    Cases,
    Pins,
    Keys,
    Relation,
    Branches,
    Replay,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Act {
    Exit,
    Travel(bool),
    Pane(bool),
    Show(Selection),
    Change(ProductChange),
    Step(bool),
    Toggle(Section),
    Policy,
    Menu(Menu),
    Dismiss,
    Pin,
    Edit,
    Choose(Relation),
    Cancel,
    Save,
    Undo,
    Revoke,
    Check,
    Tab(bool),
    Compare(Action),
}

struct Draft {
    link: Link,
    relation: Relation,
    field: Field,
}

struct Visit {
    selection: Selection,
    left: gpui::Point<gpui::Pixels>,
    right: gpui::Point<gpui::Pixels>,
    detail: bool,
    focus: Option<FocusHandle>,
}

pub(super) struct Trace {
    active: bool,
    review: Option<Box<Review>>,
    compare: FocusHandle,
    pub(super) links: Links,
    back: VecDeque<Visit>,
    forward: Vec<Visit>,
    detail: bool,
    left: ScrollHandle,
    right: ScrollHandle,
    open: Vec<Section>,
    drafts: Vec<Draft>,
    error: Option<&'static str>,
    notice: &'static str,
    menu: Option<Menu>,
    cursor: usize,
    opener: Option<FocusHandle>,
    picker: FocusHandle,
    editor: FocusHandle,
    selected: FocusHandle,
    policy: FocusHandle,
    retry: FocusHandle,
    ghosts: Vec<(Act, FocusHandle)>,
}

impl State {
    fn trace_mut(&mut self) -> Option<&mut Trace> {
        self.links.as_deref_mut().filter(|t| t.active)
    }

    pub(super) fn trace(&self) -> Option<&Trace> {
        self.links.as_deref().filter(|t| t.active)
    }
}

fn narrow(w: &Window) -> bool {
    w.viewport_size().width < px(640.)
}

fn adjacent(selection: Selection, next: bool) -> Option<Selection> {
    let links = || selection.change().links();
    let current = selection.link()?;
    let pos = links().position(|l| l == current)?;
    let target = step(pos, links().count(), if next { "down" } else { "up" });
    links().nth(target).map(Selection::Linked)
}

impl Trace {
    pub(super) fn new(cx: &Context<FoundationView>) -> Self {
        let focus = || cx.focus_handle().tab_stop(true);
        Self {
            active: false,
            review: None,
            compare: focus(),
            links: Links::default(),
            back: VecDeque::new(),
            forward: Vec::new(),
            detail: true,
            left: ScrollHandle::new(),
            right: ScrollHandle::new(),
            open: vec![
                Section::Evidence,
                Section::Source,
                Section::Changes,
                Section::Architecture,
                Section::ComparisonSource,
                Section::Impact,
                Section::ComparisonHistory,
            ],
            drafts: Vec::new(),
            error: None,
            notice: "Preview · Sample project",
            menu: None,
            cursor: 0,
            opener: None,
            picker: focus(),
            editor: cx.focus_handle(),
            selected: focus(),
            policy: focus(),
            retry: focus(),
            ghosts: [
                Act::Pin,
                Act::Step(false),
                Act::Step(true),
                Act::Edit,
                Act::Undo,
                Act::Travel(false),
                Act::Travel(true),
                Act::Menu(Menu::Keys),
                Act::Menu(Menu::Cases),
                Act::Pane(false),
            ]
            .into_iter()
            .map(|a| (a, focus()))
            .collect(),
        }
    }

    fn ghost_focus(&self, a: Act) -> Option<&FocusHandle> {
        self.ghosts
            .iter()
            .find(|(act, _)| *act == a)
            .map(|(_, h)| h)
    }

    pub(super) fn fallback(&self, w: &Window) -> &FocusHandle {
        if self.links.sample().is_none() {
            return &self.retry;
        }
        if self.menu.is_some() {
            return &self.picker;
        }
        if let Some(review) = self.comparison() {
            return review.focus(self, w);
        }
        if self.detail && narrow(w) {
            return self.ghost_focus(Act::Pane(false)).unwrap_or(&self.selected);
        }
        &self.selected
    }

    pub(super) fn enter(&mut self, w: &mut Window, cx: &mut Context<FoundationView>) {
        self.active = true;
        self.links.invalidate();
        self.fallback(w).focus(w, cx);
        self.reveal_selection();
    }

    // Scroll against the next layout. Dispatching to the old focused row
    // during a pane change would reveal the previous selection instead.
    fn reveal_selection(&self) {
        let Some(link) = self.links.sample().and_then(|s| s.selected().link()) else {
            return;
        };
        let position = link.change().links().take_while(|l| *l != link).count();
        let history_heading = usize::from(link.decision() == Decision::Restart);
        self.left.scroll_to_item(1 + position + history_heading);
    }

    fn selected_draft(&mut self) -> Option<&mut Draft> {
        let selected = self.links.sample()?.selected().link()?;
        self.drafts.iter_mut().find(|d| d.link == selected)
    }

    fn draft(&self, link: Link) -> Option<&Draft> {
        self.drafts.iter().find(|d| d.link == link)
    }

    fn snapshot(&self, selection: Selection, focus: Option<FocusHandle>) -> Visit {
        Visit {
            selection,
            left: self.left.offset(),
            right: self.right.offset(),
            detail: self.detail,
            focus,
        }
    }

    fn navigate(&mut self, act: Act, here: Visit) -> Option<FocusHandle> {
        let seen = self.links.inspection();
        if let Act::Travel(forward) = act {
            let saved = if forward {
                let v = self.forward.pop()?;
                self.back.push_back(here);
                v
            } else {
                let v = self.back.pop_back()?;
                self.forward.push(here);
                v
            };
            self.links.visit(&seen, saved.selection).ok()?;
            self.detail = saved.detail;
            self.left.set_offset(saved.left);
            self.right.set_offset(saved.right);
            return saved.focus;
        }
        let target = match act {
            Act::Show(target) => target,
            Act::Change(c) => here.selection.follow(c),
            Act::Policy => {
                if here.selection.link().is_some() {
                    here.selection
                } else {
                    Selection::Linked(DAY)
                }
            }
            Act::Step(next) => adjacent(here.selection, next)?,
            _ => return None,
        };
        let focus = match act {
            Act::Step(_) => here.focus.clone(),
            Act::Policy => {
                for section in [Section::Architecture, Section::Policy] {
                    if !self.open.contains(&section) {
                        self.open.push(section);
                    }
                }
                None
            }
            _ => None,
        };
        if !matches!(act, Act::Step(_)) {
            self.detail = target.link().is_some() && !matches!(act, Act::Change(_));
        }
        if target != here.selection {
            self.links.visit(&seen, target).ok()?;
            if target.change() != here.selection.change() {
                self.left.set_offset(Default::default());
            }
            if !matches!(act, Act::Step(_)) {
                self.right.set_offset(Default::default());
            }
            if self.back.len() == 48 {
                self.back.pop_front();
            }
            self.back.push_back(here);
            self.forward.clear();
        }
        focus
    }

    pub(super) fn key(
        &self,
        event: &KeyDownEvent,
        v: &FoundationView,
        w: &Window,
        cx: &App,
    ) -> Option<Act> {
        let k = &event.keystroke;
        let key = k.key.as_str();
        self.links.sample()?;
        let inspector = v.inspector.contains_focused(w, cx);
        if let Some(review) = self.comparison() {
            return review.key(event, inspector, w);
        }
        match key {
            "tab" => Some(Act::Tab(k.modifiers.shift)),
            "f6" => Some(Act::Pane(!(inspector || narrow(w) && self.detail))),
            "escape" if self.editor.contains_focused(w, cx) => Some(Act::Cancel),
            _ if v.input.is_focused(w) => None,
            "left" | "right" if k.modifiers.alt => Some(Act::Travel(key == "right")),
            _ if k.modifiers.modified() => None,
            "escape" if inspector || narrow(w) && self.detail => Some(Act::Pane(false)),
            "escape" => Some(Act::Exit),
            "p" if !event.is_held => Some(Act::Pin),
            "e" if !event.is_held => Some(Act::Edit),
            "up" | "down" => Some(Act::Step(key == "down")),
            _ => None,
        }
    }
}

impl FoundationView {
    // Capture the save chord before the shared multiline field inserts a newline.
    fn capture_links(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let Some(t) = self.architecture.as_deref_mut().and_then(State::trace_mut) else {
            return;
        };
        let k = &event.keystroke;
        let key = k.key.as_str();
        if self.field.composing() {
            return;
        }
        if let Some(menu) = t.menu {
            let Some(data) = t.links.sample() else { return };
            let options = menu.options(data, t.comparison());
            let act = match key {
                "escape" | "tab" => Some(Act::Dismiss),
                "enter" | "space" => options.get(t.cursor).map(|r| r.act),
                "down" | "up" | "home" | "end" if !options.is_empty() => {
                    t.cursor = step(t.cursor, options.len(), key);
                    cx.notify();
                    None
                }
                _ => None,
            };
            cx.stop_propagation();
            w.prevent_default();
            if let Some(a) = act {
                self.link_action(a, w, cx);
            }
        } else if key == "enter"
            && (k.modifiers.platform || k.modifiers.control)
            && !k.modifiers.alt
            && t.editor.contains_focused(w, cx)
            && self.panel == Some(Panel::Draft)
        {
            cx.stop_propagation();
            w.prevent_default();
            self.link_action(Act::Save, w, cx);
        }
    }

    pub(super) fn link_action(&mut self, act: Act, w: &mut Window, cx: &mut Context<Self>) {
        let Some(a) = self.architecture.as_deref_mut() else {
            return;
        };
        let Some(t) = a.links.as_deref_mut().filter(|t| t.active) else {
            return;
        };
        if t.links.checking() {
            return;
        }
        cx.notify();
        let mut focus = w.focused(cx);
        if let Some(open) = t.menu.take() {
            focus = t.opener.take();
            if let Some(h) = &focus {
                h.focus(w, cx);
            }
            if act == Act::Menu(open) || act == Act::Dismiss {
                t.links.invalidate();
                return;
            }
        }
        if act == Act::Check {
            let restore = t.links.sample().is_none();
            if t.comparison().is_none() {
                t.park(&mut self.field);
            }
            self.panel = None;
            let ticket = t.links.begin_check();
            t.retry.focus(w, cx);
            cx.on_next_frame(w, move |v, w, cx| {
                let Some(t) = v.architecture.as_deref_mut().and_then(State::trace_mut) else {
                    return;
                };
                // This simulated decision applies to the bundled sample only.
                if t.links.finish_check(ticket, true) {
                    t.notice = if restore {
                        "Access restored · Sample project"
                    } else {
                        "Sample reloaded"
                    };
                    if t.comparison().is_none() {
                        t.resume(&mut v.field, &mut v.panel, &mut v.input, cx);
                        t.reveal_selection();
                    }
                    t.fallback(w).focus(w, cx);
                    cx.notify();
                }
            });
            return;
        }
        let Some(data) = t.links.sample() else { return };
        let selected = data.selected();
        let link = selected.link();
        let seen = t.links.inspection();
        match act {
            Act::Compare(Action::Enter) if t.comparison().is_none() => {
                if self.field.composing() {
                    return;
                }
                t.park(&mut self.field);
                self.panel = None;
                let review = t.review.get_or_insert_with(|| Box::new(Review::new()));
                review.visible = true;
                t.fallback(w).focus(w, cx);
            }
            Act::Compare(Action::Exit) => {
                let Some(review) = t.review.as_deref_mut().filter(|r| r.visible) else {
                    return;
                };
                review.leave();
                t.resume(&mut self.field, &mut self.panel, &mut self.input, cx);
                t.compare.focus(w, cx);
            }
            Act::Compare(action) => {
                t.update_review(action, self.inspector.contains_focused(w, cx), w, cx)
            }
            Act::Pin if t.comparison().is_some() => t.update_review(Action::Pin, false, w, cx),
            Act::Tab(reverse) => {
                if reverse {
                    w.focus_prev(cx)
                } else {
                    w.focus_next(cx)
                }
                if let Some(h) = w.focused(cx) {
                    h.dispatch_action(&RevealControl, w, cx);
                }
                return;
            }
            Act::Menu(menu) => {
                if let Some(review) = t.review.as_deref_mut().filter(|r| r.visible) {
                    review.cancel();
                }
                t.menu = Some(menu);
                t.opener = focus;
                t.cursor = menu
                    .options(data, t.comparison())
                    .iter()
                    .position(|r| match r.act {
                        Act::Choose(candidate) => link
                            .and_then(|l| t.draft(l))
                            .is_some_and(|d| d.relation == candidate),
                        Act::Change(c) => c == selected.change(),
                        Act::Compare(Action::Switch(branch)) => {
                            t.comparison().is_some_and(|r| r.branch == branch)
                        }
                        _ => false,
                    })
                    .unwrap_or_default();
                t.picker.focus(w, cx);
            }
            Act::Revoke => {
                if let Some(review) = t.review.as_deref_mut().filter(|r| r.visible) {
                    review.cancel();
                } else {
                    t.park(&mut self.field);
                }
                self.panel = None;
                t.links.revoke();
                t.retry.focus(w, cx);
            }
            Act::Exit | Act::Travel(false) if act == Act::Exit || t.back.is_empty() => {
                t.park(&mut self.field);
                self.panel = None;
                t.active = false;
                a.detail = true;
                a.decisions.focus(w, cx);
            }
            Act::Travel(_) | Act::Show(_) | Act::Change(_) | Act::Step(_) | Act::Policy => {
                let here = t.snapshot(selected, focus);
                t.park(&mut self.field);
                let next = t.navigate(act, here);
                t.resume(&mut self.field, &mut self.panel, &mut self.input, cx);
                if act == Act::Policy {
                    t.right.scroll_to_item(3);
                    t.policy.focus(w, cx);
                } else {
                    next.as_ref()
                        .filter(|h| h.is_rendered(w))
                        .unwrap_or_else(|| t.fallback(w))
                        .focus(w, cx);
                }
                if !matches!(act, Act::Travel(_)) {
                    t.reveal_selection();
                }
                t.notice = "Preview · Sample project";
            }
            Act::Pane(detail) => {
                t.detail = detail;
                if detail {
                    t.ghost_focus(Act::Pin)
                        .filter(|_| link.is_some())
                        .unwrap_or(&self.inspector)
                        .focus(w, cx);
                } else {
                    t.selected.focus(w, cx);
                    t.reveal_selection();
                }
            }
            Act::Toggle(section) => {
                if t.open.contains(&section) {
                    t.open.retain(|s| *s != section);
                } else {
                    t.open.push(section);
                }
            }
            Act::Pin => {
                let Some(link) = link else { return };
                let pinned = data.pins().iter().any(|l| l.decision() == link.decision());
                if t.links.pin(&seen).is_ok() {
                    t.notice = if pinned {
                        "Decision unpinned"
                    } else {
                        "Decision pinned"
                    };
                }
            }
            Act::Edit => {
                let Some(link) = link else { return };
                if t.draft(link).is_none() {
                    t.drafts.push(Draft {
                        link,
                        relation: data.relation(link),
                        field: Field::default(),
                    });
                    t.resume(&mut self.field, &mut self.panel, &mut self.input, cx);
                }
                t.detail = true;
                t.right.set_offset(Default::default());
                self.input.focus(w, cx);
            }
            Act::Choose(relation) => {
                if let Some(d) = t.drafts.iter_mut().find(|d| Some(d.link) == link) {
                    d.relation = relation;
                    t.error = None;
                    self.input.focus(w, cx);
                }
            }
            Act::Save | Act::Cancel | Act::Undo => {
                let Some(link) = link else { return };
                if act == Act::Undo {
                    if t.draft(link).is_some() || t.links.undo(&seen).is_err() {
                        return;
                    }
                    t.notice = "Previous link restored";
                } else {
                    let Some(d) = t.draft(link) else { return };
                    if act == Act::Save {
                        if self.field.composing() {
                            return;
                        }
                        t.error = if self.field.limit_hit {
                            Some("Keep the reason within 500 characters.")
                        } else if data.relation(link) == d.relation {
                            Some("Choose a different link.")
                        } else {
                            match t.links.correct(&seen, d.relation, &self.field.text) {
                                Ok(()) => None,
                                Err(model::Error::Full) => {
                                    Some("This window holds eight edits. Your draft is still here.")
                                }
                                Err(_) => Some("Give a reason for the correction."),
                            }
                        };
                        if t.error.is_some() {
                            self.input.focus(w, cx);
                            return;
                        }
                    }
                    t.notice = if act == Act::Save {
                        "Link saved in this window"
                    } else {
                        "Edit canceled"
                    };
                    t.drafts.retain(|d| d.link != link);
                    t.error = None;
                    self.field = Field::default();
                    self.panel = None;
                }
                t.ghost_focus(Act::Edit)
                    .unwrap_or(&self.inspector)
                    .focus(w, cx);
            }
            Act::Check | Act::Exit | Act::Dismiss => return,
        }
        if t.links.is_current(&seen) {
            t.links.invalidate();
        }
    }
}

impl Trace {
    // Move, never copy, the active field. A new focus identity fences out
    // platform input callbacks targeting a previous link or revoked view.
    fn park(&mut self, field: &mut Field) {
        if let Some(d) = self.selected_draft() {
            d.field = std::mem::take(field).suspend();
        }
        self.error = None;
    }

    pub(super) fn resume(
        &mut self,
        field: &mut Field,
        panel: &mut Option<Panel>,
        input: &mut FocusHandle,
        cx: &Context<FoundationView>,
    ) {
        *panel = None;
        if let Some(d) = self.selected_draft() {
            *field = std::mem::take(&mut d.field);
            *input = cx.focus_handle().tab_stop(true);
            *panel = Some(Panel::Draft);
        }
    }
}

struct Page<'a> {
    ui: &'a Ui<'a>,
    trace: &'a Trace,
    data: &'a Sample,
    window: &'a Window,
}

fn relation(r: Relation) -> &'static str {
    match r {
        Relation::Supports => "Supports",
        Relation::Related => "Related",
        Relation::Contradicts => "Contradicts",
    }
}

fn small(s: impl Into<gpui::SharedString>) -> Div {
    label(s).text_size(px(11.)).line_height(px(15.))
}

fn icon(i: Icon) -> gpui::Svg {
    symbol(i).size(px(13.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_navigation_includes_the_competing_and_superseded_decisions() {
        let first = Selection::Linked(Decision::First.links().next().unwrap());
        let prior = adjacent(first, false).unwrap();
        assert_eq!(prior.link().unwrap().decision(), Decision::Restart);
        assert_eq!(adjacent(prior, false), Some(Selection::Linked(WEEK)));
        assert_eq!(adjacent(prior, true), Some(first));
        assert_eq!(adjacent(Selection::Unknown, true), None);
    }

    #[test]
    fn arrows_stay_on_the_change_and_wrap_among_its_own_links() {
        let first = Selection::Linked(WEEK).follow(ProductChange::Display);
        let next = adjacent(first, true).unwrap();
        assert_eq!(next.change(), ProductChange::Display);
        assert_eq!(next.link().unwrap().decision(), Decision::Utc);
        assert_eq!(adjacent(next, true), Some(first));
    }

    #[test]
    fn pins_open_the_exact_original_link_even_from_an_unexplained_change() {
        let mut links = Links::default();
        links.pin(&links.inspection()).unwrap();
        links
            .visit(&links.inspection(), Selection::Unknown)
            .unwrap();
        let choices = Menu::Pins.options(links.sample().unwrap(), None);
        assert_eq!(choices.len(), 1);
        assert!(matches!(choices[0].act, Act::Show(Selection::Linked(WEEK))));
        links.revoke();
        assert!(links.sample().is_none());
    }
}
