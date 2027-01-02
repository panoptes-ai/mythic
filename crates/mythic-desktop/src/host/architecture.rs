// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Native Dispatch preview. Each window owns its map, input sessions and history.
mod dialogs;
mod inspector;
mod items;
mod links;
mod view;

use super::*;
use items::*;

actions!(architecture, [RevealControl]);
use mythic_core::architecture::{
    self as model, Basis, Change, Files, Inspection, Item, Map, Owner, Status,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dialog {
    Search,
    Changes,
    Pins,
    Rename,
    Suggest,
    Accept,
    Keys,
}

#[derive(Clone, Copy)]
enum Cmd {
    Decisions,
    Link(links::Act),
    Show(Item),
    Travel(bool),
    Map,
    Inspect,
    Undo,
    Pin,
    Toggle(Item),
    Open(Dialog),
    Dismiss,
    Submit,
    Change(Change),
    Contrast,
    OwnerMenu,
    Owner(Owner),
    Evidence,
    Related,
    Expand,
}

#[derive(Default)]
struct Position {
    expanded: bool,
    offset: gpui::Point<gpui::Pixels>,
    focus: Option<FocusHandle>,
    detail: bool,
}

pub(super) struct State {
    map: Map<Position>,
    links: Option<Box<links::Trace>>,
    decisions: FocusHandle,
    pub(super) detail: bool,
    expanded: bool,
    evidence: bool,
    related: bool,
    answers: Vec<(Item, FocusHandle)>,
    canvas: ScrollHandle,
    inspector: ScrollHandle,
    caller: Option<FocusHandle>,
    dialog: Option<Dialog>,
    opened: Inspection,
    return_to: Option<FocusHandle>,
    rows: Vec<Item>,
    cursor: usize,
    list: ScrollHandle,
    sheet: ScrollHandle,
    picker: FocusHandle,
    pins: Vec<Item>,
    owner: Option<Owner>,
    choosing: bool,
    error: bool,
}

impl State {
    pub(super) fn new(cx: &Context<FoundationView>) -> Self {
        let map = Map::default();
        let answers = map
            .answers()
            .map(|i| (i, cx.focus_handle().tab_stop(true)))
            .collect();
        Self {
            answers,
            links: None,
            decisions: cx.focus_handle().tab_stop(true),
            opened: map.inspection(),
            map,
            detail: false,
            expanded: false,
            evidence: true,
            related: true,
            canvas: ScrollHandle::new(),
            inspector: ScrollHandle::new(),
            caller: None,
            dialog: None,
            return_to: None,
            rows: Vec::new(),
            cursor: 0,
            list: ScrollHandle::new(),
            sheet: ScrollHandle::new(),
            picker: cx.focus_handle().tab_stop(true),
            pins: Vec::new(),
            owner: None,
            choosing: false,
            error: false,
        }
    }

    pub(super) fn restore(
        &self,
        view: &FoundationView,
        w: &mut Window,
        cx: &mut Context<FoundationView>,
    ) {
        let focus = if let Some(trace) = self.trace() {
            trace.fallback(w)
        } else if self.dialog.is_some() {
            &view.dismiss
        } else if self.detail {
            &view.inspector
        } else {
            &view.focus
        };
        focus.focus(w, cx);
    }

    pub(super) fn input_limit(&self) -> usize {
        match self.dialog {
            _ if self.trace().is_some() => model::NOTE_LIMIT,
            Some(Dialog::Rename) => model::NAME_LIMIT,
            Some(Dialog::Suggest) => model::NOTE_LIMIT,
            _ => field::SEARCH_LIMIT,
        }
    }

    fn position(&self, focus: Option<FocusHandle>) -> Position {
        Position {
            expanded: self.expanded,
            offset: self.inspector.offset(),
            focus,
            detail: self.detail,
        }
    }

    fn sync_answers(&mut self, cx: &Context<FoundationView>) {
        // Existing answers never change identity or disappear. Only insert
        // new rows, so a background refresh keeps the user's focus.
        for (position, item) in self.map.answers().enumerate() {
            if self.answers.get(position).is_none_or(|(i, _)| *i != item) {
                self.answers
                    .insert(position, (item, cx.focus_handle().tab_stop(true)));
            }
        }
    }

    fn owners(&self) -> impl Iterator<Item = Owner> {
        let current = self.map.owner(self.map.selected());
        [Owner::Spool, Owner::Gateway, Owner::Relay]
            .into_iter()
            .filter(move |o| Some(*o) != current)
    }

    fn can_submit(&self, field: &Field) -> bool {
        if field.composing() || field.limit_hit || self.map.checking() {
            return false;
        }
        match self.dialog {
            Some(Dialog::Pins) => !self.pins.is_empty() || !self.map.pins().is_empty(),
            Some(Dialog::Rename) => model::valid_text(&field.text, model::NAME_LIMIT, false),
            Some(Dialog::Suggest) => {
                self.map.can_suggest()
                    && self.owner.is_some()
                    && !field.text.trim().is_empty()
                    && model::valid_text(&field.text, model::NOTE_LIMIT, true)
            }
            Some(Dialog::Accept) => self.map.can_accept(),
            _ => false,
        }
    }

    fn submit(&mut self, field: &Field) -> Result<Option<Item>, model::Error> {
        if !self.can_submit(field) {
            return Err(model::Error::Invalid);
        }
        match self.dialog {
            Some(Dialog::Pins) => self.map.set_pins(&self.opened, &self.pins)?,
            Some(Dialog::Rename) => self.map.rename(&self.opened, &field.text)?,
            Some(Dialog::Suggest) => {
                return self
                    .map
                    .suggest(
                        &self.opened,
                        self.owner.ok_or(model::Error::Invalid)?,
                        &field.text,
                    )
                    .map(Some);
            }
            Some(Dialog::Accept) => self.map.accept(&self.opened)?,
            _ => return Err(model::Error::Invalid),
        }
        Ok(None)
    }

    fn focus_map(
        &mut self,
        fallback: &FocusHandle,
        w: &mut Window,
        cx: &mut Context<FoundationView>,
    ) {
        self.detail = false;
        let selected = self
            .answers
            .iter()
            .find(|(i, _)| *i == self.map.selected())
            .map(|(_, h)| h);
        self.caller
            .as_ref()
            .filter(|h| h.is_rendered(w))
            .or(selected)
            .unwrap_or(fallback)
            .focus(w, cx);
    }
}

fn toggle(pins: &mut Vec<Item>, item: Item) {
    if pins.contains(&item) {
        pins.retain(|&p| p != item)
    } else {
        pins.push(item)
    }
}

fn step(current: usize, len: usize, key: &str) -> usize {
    match key {
        "home" => 0,
        "end" => len - 1,
        "up" => (current + len - 1) % len,
        _ => (current + 1) % len,
    }
}

impl FoundationView {
    pub(super) fn architecture_key(
        &mut self,
        event: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(trace) = self.architecture.as_deref().and_then(State::trace) {
            if let Some(act) = trace.key(event, self, w, cx) {
                cx.stop_propagation();
                self.link_action(act, w, cx);
            }
            return;
        }
        let Some(a) = self.architecture.as_deref_mut() else {
            return;
        };
        let k = &event.keystroke;
        let key = k.key.as_str();
        let inspector = self.inspector.contains_focused(w, cx);
        let cmd = match key {
            "tab" => {
                let last = match a.dialog {
                    Some(Dialog::Keys) => &self.last,
                    Some(Dialog::Search) if a.rows.is_empty() => &self.input,
                    Some(Dialog::Changes | Dialog::Search) => &self.last,
                    _ if a.can_submit(&self.field) => &self.last,
                    _ => &self.revert,
                };
                if a.dialog.is_some() && k.modifiers.shift && self.dismiss.is_focused(w) {
                    last.focus(w, cx)
                } else if a.dialog.is_some() && !k.modifiers.shift && last.is_focused(w) {
                    self.dismiss.focus(w, cx)
                } else if k.modifiers.shift {
                    w.focus_prev(cx)
                } else {
                    w.focus_next(cx)
                }
                if let Some(focus) = w.focused(cx) {
                    focus.dispatch_action(&RevealControl, w, cx);
                }
                cx.stop_propagation();
                return;
            }
            "up" | "down" if a.dialog == Some(Dialog::Changes) => {
                if key == "up" {
                    if a.picker.is_focused(w) {
                        self.last.focus(w, cx)
                    } else {
                        w.focus_prev(cx)
                    }
                } else if self.last.is_focused(w) {
                    a.picker.focus(w, cx)
                } else {
                    w.focus_next(cx)
                }
                cx.stop_propagation();
                return;
            }
            "escape" if a.choosing => Cmd::OwnerMenu,
            "escape" if a.dialog.is_some() => Cmd::Dismiss,
            "up" | "down" if a.dialog == Some(Dialog::Suggest) && a.picker.is_focused(w) => {
                let next = if a.owner.is_none() && key == "up" {
                    a.owners().last()
                } else {
                    a.owners().find(|&owner| Some(owner) != a.owner)
                };
                let Some(owner) = next else { return };
                Cmd::Owner(owner)
            }
            "up" | "down" | "home" | "end"
                if !a.rows.is_empty()
                    && matches!(a.dialog, Some(Dialog::Search | Dialog::Pins)) =>
            {
                a.cursor = step(a.cursor, a.rows.len(), key);
                a.list.scroll_to_item(a.cursor);
                cx.notify();
                cx.stop_propagation();
                return;
            }
            "enter" if a.dialog == Some(Dialog::Search) && self.input.is_focused(w) => {
                let Some(&i) = a.rows.get(a.cursor) else {
                    return;
                };
                Cmd::Show(i)
            }
            "enter"
                if (a.dialog == Some(Dialog::Rename) && self.input.is_focused(w))
                    || (a.dialog == Some(Dialog::Pins) && a.picker.is_focused(w)) =>
            {
                Cmd::Submit
            }
            _ if a.dialog.is_some() => return,
            "k" if k.modifiers.platform || k.modifiers.control => Cmd::Open(Dialog::Search),
            "left" | "right" if k.modifiers.alt => Cmd::Travel(key == "right"),
            "f6" if !inspector && !(a.detail && w.viewport_size().width <= px(760.)) => {
                Cmd::Inspect
            }
            "escape" | "f6" => Cmd::Map,
            "up" | "down" | "home" | "end" if !k.modifiers.modified() => {
                let Some(i) = a.answers.iter().position(|(_, h)| h.is_focused(w)) else {
                    return;
                };
                let n = step(i, a.answers.len(), key);
                let (item, handle) = &a.answers[n];
                handle.focus(w, cx);
                a.canvas.scroll_to_item(n + 1);
                cx.stop_propagation();
                if w.viewport_size().width <= px(760.) {
                    cx.notify();
                    return;
                }
                Cmd::Show(*item)
            }
            _ => return,
        };
        cx.stop_propagation();
        self.command(cmd, w, cx);
    }

    fn command(&mut self, mut cmd: Cmd, w: &mut Window, cx: &mut Context<Self>) {
        let Some(a) = self.architecture.as_deref_mut() else {
            return;
        };
        if let Cmd::Link(act) = cmd {
            self.link_action(act, w, cx);
            return;
        }
        if a.trace().is_some() {
            return;
        }
        let selected = a.map.selected();
        let narrow = w.viewport_size().width <= px(760.);
        let in_inspector = self.inspector.contains_focused(w, cx);
        let focus = w.focused(cx);
        cx.notify();
        if let Cmd::Open(dialog) = cmd {
            if a.dialog.is_some() || a.map.checking() {
                return;
            }
            a.opened = a.map.inspection();
            a.return_to = focus;
            a.dialog = Some(dialog);
            a.cursor = 0;
            a.error = false;
            a.choosing = false;
            a.owner = None;
            a.list = ScrollHandle::new();
            a.sheet = ScrollHandle::new();
            self.field = Field::default();
            self.panel = match dialog {
                Dialog::Suggest => Some(Panel::Draft),
                Dialog::Search | Dialog::Rename => Some(Panel::Palette),
                _ => None,
            };
            self.input = cx.focus_handle().tab_stop(true);
            match dialog {
                Dialog::Pins => {
                    a.pins = a.map.pins().to_vec();
                    if a.pins.is_empty() {
                        a.pins.push(selected)
                    }
                    a.rows = a.pins.clone();
                    for i in std::iter::once(selected).chain(a.map.items()) {
                        if !a.rows.contains(&i) {
                            a.rows.push(i)
                        }
                    }
                    a.cursor = a
                        .rows
                        .iter()
                        .position(|i| *i == selected)
                        .unwrap_or_default();
                    a.list.scroll_to_item(a.cursor);
                    a.picker.focus(w, cx);
                }
                Dialog::Search => {
                    a.filter("");
                    self.input.focus(w, cx);
                }
                Dialog::Rename => {
                    self.field = Field::new(a.map.name().to_owned());
                    self.field.select_all();
                    self.input.focus(w, cx);
                }
                Dialog::Changes | Dialog::Suggest => a.picker.focus(w, cx),
                Dialog::Accept => self.revert.focus(w, cx),
                Dialog::Keys => self.dismiss.focus(w, cx),
            }
            return;
        }

        let from_dialog = a.dialog.is_some();
        if from_dialog {
            match cmd {
                Cmd::OwnerMenu => {
                    a.choosing = !a.choosing;
                    a.picker.focus(w, cx);
                    return;
                }
                Cmd::Owner(owner) => {
                    a.owner = Some(owner);
                    a.choosing = false;
                    a.picker.focus(w, cx);
                    return;
                }
                Cmd::Toggle(item) => {
                    toggle(&mut a.pins, item);
                    if let Some(i) = a.rows.iter().position(|&r| r == item) {
                        a.cursor = i;
                    }
                    a.picker.focus(w, cx);
                    return;
                }
                Cmd::Submit => match a.submit(&self.field) {
                    Err(_) => {
                        a.error = true;
                        return;
                    }
                    Ok(Some(item)) => {
                        a.sync_answers(cx);
                        cmd = Cmd::Show(item);
                    }
                    Ok(None) if a.dialog == Some(Dialog::Accept) => cmd = Cmd::Inspect,
                    Ok(None) => cmd = Cmd::Dismiss,
                },
                Cmd::Contrast => {
                    self.high_contrast = !self.high_contrast;
                    return;
                }
                Cmd::Show(_) | Cmd::Change(_) | Cmd::Dismiss => {}
                _ => return,
            }
            self.panel = None;
            self.field = Field::default();
            a.dialog = None;
            a.rows.clear();
            a.pins.clear();
            if let Some(h) = a.return_to.take().filter(|h| h.is_rendered(w)) {
                h.focus(w, cx)
            } else if a.detail {
                self.inspector.focus(w, cx)
            } else {
                self.focus.focus(w, cx)
            }
        }

        if matches!(cmd, Cmd::Undo) {
            let Ok(item) = a.map.undo(&a.map.inspection()) else {
                return;
            };
            cmd = Cmd::Show(item);
        }
        let position = a.position(if in_inspector || from_dialog {
            w.focused(cx)
        } else {
            None
        });
        match cmd {
            Cmd::Decisions if selected == Item::Expiry && !a.map.checking() => {
                let trace = a
                    .links
                    .get_or_insert_with(|| Box::new(links::Trace::new(cx)));
                trace.enter(w, cx);
                trace.resume(&mut self.field, &mut self.panel, &mut self.input, cx);
            }
            Cmd::Show(item) => {
                if a.map.visit(item, position) {
                    a.expanded = false;
                    a.inspector.set_offset(gpui::Point::default());
                }
                if !in_inspector && !from_dialog {
                    a.caller = focus;
                }
                a.detail = in_inspector || from_dialog || narrow;
                if a.detail {
                    self.inspector.focus(w, cx);
                }
            }
            Cmd::Travel(forward) => {
                if let Some(saved) = a.map.travel(forward, position) {
                    a.detail = saved.detail;
                    a.expanded = saved.expanded;
                    a.inspector.set_offset(saved.offset);
                    if !a.detail {
                        a.focus_map(&self.focus, w, cx)
                    } else {
                        saved
                            .focus
                            .as_ref()
                            .filter(|h| h.is_rendered(w))
                            .unwrap_or(&self.inspector)
                            .focus(w, cx)
                    }
                }
            }
            Cmd::Change(change) => {
                let refresh = a.map.begin(change);
                cx.on_next_frame(w, move |view, _, cx| {
                    if let Some(a) = &mut view.architecture
                        && a.map.finish(refresh)
                    {
                        a.sync_answers(cx);
                        cx.notify();
                    }
                });
            }
            Cmd::Pin => {
                let mut pins = a.map.pins().to_vec();
                toggle(&mut pins, selected);
                a.error = a.map.set_pins(&a.map.inspection(), &pins).is_err();
            }
            Cmd::Map => a.focus_map(&self.focus, w, cx),
            Cmd::Inspect => {
                if !from_dialog {
                    a.caller = focus;
                }
                a.detail = true;
                self.inspector.focus(w, cx)
            }
            Cmd::Evidence => a.evidence = !a.evidence,
            Cmd::Related => a.related = !a.related,
            Cmd::Expand => a.expanded = !a.expanded,
            _ => {}
        }
    }
}
