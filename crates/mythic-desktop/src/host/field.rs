// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Small window-local input surface for the replay. Native ranges are UTF-16,
//! internal endpoints are UTF-8 bytes. User navigation follows graphemes.
use super::*;
use gpui::{
    ClipboardEntry, ClipboardItem, Entity, HighlightStyle, InputHandler, Pixels, Point, TextLayout,
    UTF16Selection,
    accesskit::{Node, TextPosition, TextSelection},
    canvas, fill, point,
};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

pub(super) const SEARCH_LIMIT: usize = 100;
pub(super) const DRAFT_LIMIT: usize = 1_200;

// ClipboardItem::text also serializes file paths and combines unrelated entries.
fn plain_text(item: &ClipboardItem) -> Option<&str> {
    match item.entries() {
        [ClipboardEntry::String(s)] if !s.text().is_empty() => Some(s.text()),
        _ => None,
    }
}

fn byte(text: &str, units: usize) -> usize {
    let mut pos = 0;
    for (idx, ch) in text.char_indices() {
        pos += ch.len_utf16();
        if pos > units {
            return idx;
        }
    }
    text.len()
}

fn bytes(text: &str, range: Range<usize>) -> Range<usize> {
    byte(text, range.start)..byte(text, range.end.max(range.start))
}

// AccessKit uses UTF-8 byte lengths per selectable character, not UTF-16.
// Its length slots are u8. Fall back to scalars for exceptional clusters
// (e.g. hundreds of combining marks) rather than truncating a length.
fn character_lengths(line: &str) -> Vec<u8> {
    let mut lengths = Vec::new();
    for cluster in line.graphemes(true) {
        if let Ok(length) = u8::try_from(cluster.len()) {
            lengths.push(length);
        } else {
            lengths.extend(cluster.chars().map(|c| c.len_utf8() as u8));
        }
    }
    lengths
}

fn accessible_text(tree: &mut gpui::A11ySubtreeBuilder, text: &str, anchor: usize, cursor: usize) {
    // Keep the hard break in its preceding run and give a trailing empty
    // line its own position. A backward selection retains its direction.
    let trailing = (text.is_empty() || text.ends_with('\n')).then_some("");
    let mut start = 0;
    let origin = TextPosition {
        node: tree.synthetic_node_id(0usize),
        character_index: 0,
    };
    let mut selection = TextSelection {
        anchor: origin,
        focus: origin,
    };
    for (i, line) in text.split_inclusive('\n').chain(trailing).enumerate() {
        let node = tree.synthetic_node_id(i);
        let lengths = character_lengths(line);
        let end = start + line.len();
        for (offset, position) in [
            (anchor, &mut selection.anchor),
            (cursor, &mut selection.focus),
        ] {
            if (start..=end).contains(&offset) {
                let mut byte = start;
                let character_index = lengths
                    .iter()
                    .take_while(|&&len| {
                        byte += usize::from(len);
                        byte <= offset
                    })
                    .count();
                *position = TextPosition {
                    node,
                    character_index,
                };
            }
        }
        let mut run = Node::new(Role::TextRun);
        run.set_value(line);
        run.set_character_lengths(lengths);
        tree.push_child(node, run);
        start = end;
    }
    tree.parent_node().set_text_selection(selection);
}

// Only the replaced span needs saving, even if the IME updates it many times.
struct Composition {
    span: Range<usize>,
    original: String,
    anchor: usize,
    cursor: usize,
}

#[derive(Default)]
pub(super) struct Field {
    pub text: String,
    anchor: usize,
    cursor: usize,
    composition: Option<Composition>,
    layout: Option<TextLayout>,
    dragging: bool,
    reveal: bool,
    pub limit_hit: bool,
    scroll: ScrollHandle,
}

impl Field {
    pub fn new(text: String) -> Self {
        Self {
            text,
            ..Self::default()
        }
    }

    fn range(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }
    fn units(&self, idx: usize) -> usize {
        self.text[..idx].encode_utf16().count()
    }
    fn utf16(&self, range: Range<usize>) -> Range<usize> {
        self.units(range.start)..self.units(range.end)
    }

    // Queries may report an adjusted range. Never silently expand a native edit
    // that splits a surrogate pair, runs past the end or reverses its endpoints.
    fn exact_range(&self, range: Range<usize>) -> Option<Range<usize>> {
        let r = bytes(&self.text, range.clone());
        (self.utf16(r.clone()) == range).then_some(r)
    }

    fn floor_grapheme(&self, offset: usize) -> usize {
        if offset >= self.text.len() {
            return self.text.len();
        }
        self.text
            .grapheme_indices(true)
            .rev()
            .find_map(|(i, _)| (i <= offset).then_some(i))
            .unwrap_or(0)
    }

    fn ceil_grapheme(&self, offset: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .find_map(|(i, _)| (i >= offset).then_some(i))
            .unwrap_or(self.text.len())
    }

    pub fn end(&mut self) {
        self.move_cursor("end", false);
    }
    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.cursor = self.text.len();
    }

    pub fn suspend(mut self) -> Self {
        self.cancel_composition();
        self.layout = None;
        self.dragging = false;
        self
    }

    pub fn composing(&self) -> bool {
        self.composition.is_some()
    }

    fn marked(&self) -> Option<Range<usize>> {
        self.composition.as_ref().map(|edit| edit.span.clone())
    }

    fn cancel_composition(&mut self) {
        if let Some(edit) = self.composition.take() {
            self.text.replace_range(edit.span, &edit.original);
            self.anchor = edit.anchor;
            self.cursor = edit.cursor;
            self.layout = None;
        }
    }

    fn select(&mut self, range: Range<usize>) {
        if self.composing() {
            self.anchor = range.start;
            self.cursor = range.end;
        } else if range.is_empty() {
            self.cursor = self.ceil_grapheme(range.end);
            self.anchor = self.cursor;
        } else {
            self.anchor = self.floor_grapheme(range.start);
            self.cursor = self.ceil_grapheme(range.end);
        }
        self.reveal = true;
    }

    fn replace(
        &mut self,
        range: Option<Range<usize>>,
        value: &str,
        mark: bool,
        selected: Option<Range<usize>>,
        limit: usize,
    ) {
        let old = if let Some(range) = range {
            let Some(old) = self.exact_range(range) else {
                return;
            };
            old
        } else {
            self.marked().unwrap_or_else(|| self.range())
        };
        // XIM can send an empty preedit before committing. Wayland also
        // cancels by explicitly deleting the marked range on focus loss.
        if value.is_empty() && (mark || self.marked().as_ref() == Some(&old)) {
            self.cancel_composition();
            return;
        }
        let left = self.text.encode_utf16().count() - self.text[old.clone()].encode_utf16().count();
        if value.len() > limit * 3 || left + value.encode_utf16().count() > limit {
            if !mark {
                self.cancel_composition();
            }
            self.limit_hit = true;
            return;
        }
        self.limit_hit = false;
        self.composition = if mark {
            let mut edit = self
                .composition
                .take()
                .filter(|edit| edit.span == old)
                .unwrap_or_else(|| Composition {
                    span: old.clone(),
                    original: self.text[old.clone()].to_owned(),
                    anchor: self.anchor,
                    cursor: self.cursor,
                });
            edit.span.end = old.start + value.len();
            Some(edit)
        } else {
            None
        };
        self.text.replace_range(old.clone(), value);
        let range = selected
            .map(|r| bytes(value, r))
            .unwrap_or(value.len()..value.len());
        self.select(old.start + range.start..old.start + range.end);
        self.layout = None;
    }

    fn hit(&self, pos: Point<Pixels>) -> Option<usize> {
        let idx = self
            .layout
            .as_ref()?
            .index_for_position(pos)
            .unwrap_or_else(|i| i);
        Some(self.floor_grapheme(idx))
    }

    fn move_cursor(&mut self, key: &str, shift: bool) {
        self.reveal = true;
        let selection = self.range();
        self.cursor = match key {
            "home" => 0,
            "end" => self.text.len(),
            "left" if !shift && !selection.is_empty() => selection.start,
            "right" if !shift && !selection.is_empty() => selection.end,
            "left" => self.floor_grapheme(self.cursor.saturating_sub(1)),
            "right" => self.ceil_grapheme(self.cursor + 1),
            _ => self.cursor,
        };
        if !shift {
            self.anchor = self.cursor;
        }
    }

    fn selected_text(&self) -> Option<&str> {
        let range = self.range();
        (!self.composing() && !range.is_empty()).then(|| &self.text[range])
    }
}

impl FoundationView {
    pub(super) fn field_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let key = &event.keystroke;
        let command = (key.modifiers.platform || key.modifiers.control) && !key.modifiers.alt;
        let editable = matches!(self.panel, Some(Panel::Palette | Panel::Draft));
        if !self.input.is_focused(window)
            || self.field.composing()
            || (!editable && self.panel != Some(Panel::Brief))
        {
            return false;
        }
        match key.key.as_str() {
            "a" if command => self.field.select_all(),
            "c" | "x" if command && (editable || key.key == "c") => {
                if let Some(selected) = self.field.selected_text() {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(selected.to_owned()));
                    if key.key == "x" {
                        self.edit(None, "", false, None, window, cx);
                    }
                }
            }
            "v" if command && editable => {
                if let Some(item) = cx.read_from_clipboard()
                    && let Some(text) = plain_text(&item)
                {
                    self.edit(None, text, false, None, window, cx);
                }
            }
            "up" | "down" if self.panel != Some(Panel::Palette) => {
                if let Some(layout) = &self.field.layout
                    && let Some(pos) = layout.position_for_index(self.field.cursor)
                {
                    let dy = if key.key == "up" { -10. } else { 30. };
                    if let Some(i) = self.field.hit(pos + point(px(0.), px(dy))) {
                        self.field.cursor = i;
                        self.field.reveal = true;
                        if !key.modifiers.shift {
                            self.field.anchor = i;
                        }
                    }
                }
            }
            "home" | "end" | "left" | "right" => {
                self.field.move_cursor(&key.key, key.modifiers.shift)
            }
            "backspace" | "delete" if editable => {
                if self.field.range().is_empty() {
                    self.field
                        .move_cursor(if key.key == "delete" { "right" } else { "left" }, true);
                }
                self.edit(None, "", false, None, window, cx);
            }
            "enter" if self.panel == Some(Panel::Draft) => {
                self.edit(None, "\n", false, None, window, cx)
            }
            _ => return false,
        }
        window.notify_text_selection_changed(&self.input);
        cx.notify();
        true
    }

    pub(super) fn input_box(
        &self,
        name: &'static str,
        height: f32,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let field = &self.field;
        let selection = field.range();
        let highlight = field.marked().unwrap_or(selection.clone());
        // Trailing space gives an empty final line a hit target and a caret.
        let displayed = gpui::SharedString::from(format!("{} ", field.text));
        let text = StyledText::new(displayed.clone()).with_highlights([(
            highlight,
            HighlightStyle {
                background_color: Some(rgb(0xcddaff).into()),
                ..Default::default()
            },
        )]);
        let layout = text.layout().clone();
        let view = cx.entity();
        let handle = self.input.clone();
        let anchor = field.anchor;
        let cursor = field.cursor;
        let scroll = field.scroll.clone();
        let show_cursor = selection.is_empty();
        let reveal = field.reveal;
        let read_only = self.panel == Some(Panel::Brief);
        div()
            .id(name)
            .role(if self.panel == Some(Panel::Palette) {
                Role::TextInput
            } else {
                Role::MultilineTextInput
            })
            .aria_label(name)
            .a11y_synthetic_children(move |tree| {
                if read_only {
                    tree.parent_node().set_read_only();
                }
                if let Some(text) = displayed.strip_suffix(' ') {
                    accessible_text(tree, text, anchor, cursor);
                }
            })
            .when(self.panel == Some(Panel::Palette), |d| {
                d.aria_placeholder(name)
            })
            .track_focus(&self.input)
            .tab_stop(true)
            .focus(|s| s.border_color(rgb(BLUE)))
            .border_1()
            .border_color(self.edge())
            .rounded_md()
            .when(
                self.architecture.is_none() && self.panel == Some(Panel::Palette),
                |d| d.border_color(gpui::transparent_black()),
            )
            .bg(rgb(PAPER))
            .cursor_text()
            .p(px(9.))
            .h(px(height))
            .w_full()
            .flex_none()
            .overflow_y_scroll()
            .track_scroll(&field.scroll)
            .text_size(px(13.))
            .line_height(px(20.))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, e: &gpui::MouseDownEvent, w, cx| {
                    view.input.focus(w, cx);
                    if let Some(i) = view.field.hit(e.position) {
                        if !e.modifiers.shift {
                            view.field.anchor = i;
                        }
                        view.field.cursor = i;
                        view.field.dragging = true;
                        w.notify_text_selection_changed(&view.input);
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(|view, e: &gpui::MouseMoveEvent, w, cx| {
                if view.field.dragging
                    && let Some(i) = view.field.hit(e.position)
                {
                    view.field.cursor = i;
                    w.notify_text_selection_changed(&view.input);
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|view, _, _, _| view.field.dragging = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|view, _, _, _| view.field.dragging = false),
            )
            .child(
                div()
                    .relative()
                    .w_full()
                    .when(
                        field.text.is_empty()
                            && (self.panel == Some(Panel::Palette) || self.architecture.is_some()),
                        |d| d.child(label(name).absolute().left(px(3.)).w_full().truncate()),
                    )
                    .child(text)
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, cx| {
                                if !read_only {
                                    window.handle_input(
                                        &handle,
                                        FieldInput {
                                            view: view.clone(),
                                            focus: handle.clone(),
                                            bounds,
                                        },
                                        cx,
                                    );
                                }
                                if handle.is_focused(window)
                                    && let Some(pos) = layout.position_for_index(cursor)
                                {
                                    if show_cursor {
                                        window.paint_quad(fill(
                                            Bounds::new(pos, size(px(1.5), px(18.))),
                                            rgb(BLUE),
                                        ));
                                    }
                                    let visible = scroll.bounds();
                                    let dy = (visible.top() - pos.y).max(px(0.))
                                        + (visible.bottom() - pos.y - px(20.)).min(px(0.));
                                    if reveal && dy != px(0.) {
                                        scroll.set_offset(scroll.offset() + point(px(0.), dy));
                                        window.request_animation_frame();
                                    }
                                }
                                view.update(cx, |view, _| {
                                    view.field.layout = Some(layout);
                                    view.field.reveal = false;
                                });
                            },
                        )
                        .absolute()
                        .inset_0(),
                    ),
            )
    }

    fn edit(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        mark: bool,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let limit = match self.panel {
            _ if let Some(map) = &self.architecture => map.input_limit(),
            Some(Panel::Palette) => SEARCH_LIMIT,
            Some(Panel::Draft) => DRAFT_LIMIT,
            _ => return,
        };
        if !self.input.is_focused(window) {
            return;
        }
        self.field.replace(range, text, mark, selected, limit);
        if let Some(map) = &mut self.architecture {
            map.filter(&self.field.text);
        } else if self.panel == Some(Panel::Palette) {
            self.filter();
        }
        window.notify_text_input_changed(&self.input);
        cx.notify();
    }
}

// An old platform handler may still be installed between a panel change
// and the next paint. Its focus handle belongs to exactly one input session.
struct FieldInput {
    view: Entity<FoundationView>,
    focus: FocusHandle,
    bounds: Bounds<Pixels>,
}

impl FieldInput {
    fn current<'a>(&self, window: &Window, cx: &'a App) -> Option<&'a Field> {
        let view = self.view.read(cx);
        (self.focus == view.input
            && self.focus.is_focused(window)
            && matches!(view.panel, Some(Panel::Draft | Panel::Palette)))
        .then_some(&view.field)
    }

    fn change(
        &self,
        w: &mut Window,
        cx: &mut App,
        f: impl FnOnce(&mut FoundationView, &mut Window, &mut Context<FoundationView>),
    ) {
        if self.current(w, cx).is_some() {
            self.view.update(cx, |view, cx| f(view, w, cx));
        }
    }
}

impl InputHandler for FieldInput {
    fn accepts_text_input(&mut self, w: &mut Window, cx: &mut App) -> bool {
        self.current(w, cx).is_some()
    }
    fn prefers_ime_for_printable_keys(&mut self, w: &mut Window, cx: &mut App) -> bool {
        self.accepts_text_input(w, cx)
    }

    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        w: &mut Window,
        cx: &mut App,
    ) -> Option<String> {
        let field = self.current(w, cx)?;
        let r = bytes(&field.text, range);
        *actual = Some(field.utf16(r.clone()));
        Some(field.text[r].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        w: &mut Window,
        cx: &mut App,
    ) -> Option<UTF16Selection> {
        let field = self.current(w, cx)?;
        Some(UTF16Selection {
            range: field.utf16(field.range()),
            reversed: field.anchor > field.cursor,
        })
    }
    fn set_selected_text_range(&mut self, range: Range<usize>, w: &mut Window, cx: &mut App) {
        self.change(w, cx, |view, w, cx| {
            let field = &mut view.field;
            let Some(r) = field.exact_range(range) else {
                return;
            };
            field.select(r);
            w.notify_text_selection_changed(&view.input);
            cx.notify();
        });
    }

    fn text_length_utf16(&mut self, w: &mut Window, cx: &mut App) -> Option<usize> {
        Some(self.current(w, cx)?.text.encode_utf16().count())
    }
    fn marked_text_range(&mut self, w: &mut Window, cx: &mut App) -> Option<Range<usize>> {
        let field = self.current(w, cx)?;
        Some(field.utf16(field.marked()?))
    }
    fn unmark_text(&mut self, w: &mut Window, cx: &mut App) {
        self.change(w, cx, |view, w, cx| {
            if view.field.composition.take().is_some() {
                view.field.select(view.field.range());
            }
            w.notify_text_input_changed(&view.input);
            cx.notify();
        });
    }

    fn replace_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        s: &str,
        w: &mut Window,
        cx: &mut App,
    ) {
        self.change(w, cx, |view, w, cx| view.edit(r, s, false, None, w, cx));
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        s: &str,
        sel: Option<Range<usize>>,
        w: &mut Window,
        cx: &mut App,
    ) {
        self.change(w, cx, |view, w, cx| view.edit(r, s, true, sel, w, cx));
    }
    fn paste(&mut self, item: ClipboardItem, w: &mut Window, cx: &mut App) {
        if let Some(text) = plain_text(&item) {
            self.replace_text_in_range(None, text, w, cx);
        }
    }
    fn element_bounds(&mut self, w: &mut Window, cx: &mut App) -> Option<Bounds<Pixels>> {
        self.current(w, cx).map(|_| self.bounds)
    }
    fn bounds_for_range(
        &mut self,
        r: Range<usize>,
        w: &mut Window,
        cx: &mut App,
    ) -> Option<Bounds<Pixels>> {
        let field = self.current(w, cx)?;
        let start = byte(&field.text, r.start);
        Some(Bounds::new(
            field.layout.as_ref()?.position_for_index(start)?,
            size(px(1.), px(20.)),
        ))
    }
    fn character_index_for_point(
        &mut self,
        p: Point<Pixels>,
        w: &mut Window,
        cx: &mut App,
    ) -> Option<usize> {
        let field = self.current(w, cx)?;
        Some(field.units(field.hit(p)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessible_lengths_cover_the_exact_text_even_for_long_clusters() {
        assert_eq!(character_lengths("e\u{301}👩‍💻\r\n"), [3, 11, 2]);
        let pathological = format!("a{}", "\u{301}".repeat(300));
        let bytes: usize = character_lengths(&pathological)
            .into_iter()
            .map(usize::from)
            .sum();
        assert_eq!(bytes, pathological.len());
    }

    #[test]
    fn composition_offsets_are_relative_and_surrogates_stay_whole() {
        let mut f = Field::new("🦀z".into());
        f.replace(Some(2..3), "東京", true, Some(1..2), DRAFT_LIMIT);
        assert_eq!(f.utf16(f.range()), 3..4);
        assert_eq!(f.selected_text(), None);
        f.replace(None, "京", false, None, DRAFT_LIMIT);
        assert_eq!(f.text, "🦀京");
        assert!(!f.composing());
    }

    #[test]
    fn only_queries_adjust_invalid_utf16_ranges() {
        let mut f = Field::new("🦀京".into());
        f.select_all();
        for range in [1..2, 1..usize::MAX, 0..4, Range { start: 3, end: 0 }] {
            f.replace(Some(range), "x", false, None, SEARCH_LIMIT);
            assert_eq!(f.selected_text(), Some("🦀京"));
        }
        assert_eq!(bytes(&f.text, 1..usize::MAX), 0..f.text.len());
        f.replace(Some(0..3), "x", false, None, SEARCH_LIMIT);
        assert_eq!(f.text, "x");
    }

    #[test]
    fn overflow_preserves_the_caret_and_allows_a_shorter_replacement() {
        for limit in [SEARCH_LIMIT, DRAFT_LIMIT] {
            let mut f = Field::new("a".repeat(limit - 1));
            f.end();
            f.replace(None, "🦀", false, None, limit);
            assert!(f.limit_hit);
            assert_eq!(f.text, "a".repeat(limit - 1));
            assert_eq!(f.range(), limit - 1..limit - 1);
            f.move_cursor("left", true);
            f.replace(None, "🦀", false, None, limit);
            assert!(!f.limit_hit);
            assert!(f.text.ends_with('🦀'));
            assert_eq!(f.utf16(f.range()), limit..limit);
        }
    }

    #[test]
    fn backward_selection_and_deletion_use_whole_graphemes() {
        let mut f = Field::new("e\u{301}👩‍💻🇯🇵".into());
        f.end();
        for cluster in ["🇯🇵", "👩‍💻", "e\u{301}"] {
            f.move_cursor("left", true);
            assert_eq!(f.selected_text(), Some(cluster));
            assert!(f.anchor > f.cursor);
            f.replace(None, "", false, None, DRAFT_LIMIT);
        }
        assert!(f.text.is_empty());
    }

    #[test]
    fn cancelled_or_rejected_preedit_restores_backward_selection() {
        for (value, mark) in [("", true), ("", false), ("東京", false)] {
            let mut f = Field::new("abc".into());
            f.end();
            f.move_cursor("left", true);
            f.replace(None, "t", true, None, 3);
            f.replace(None, "と", true, None, 3);
            f.replace(None, value, mark, None, 3);
            assert_eq!(f.selected_text(), Some("c"));
            assert_eq!((f.anchor, f.cursor), (3, 2));
            assert_eq!(f.limit_hit, !value.is_empty());
        }
    }

    #[test]
    fn suspending_a_draft_drops_only_uncommitted_input() {
        let mut f = Field::new("one\ntwo".into());
        f.end();
        f.replace(None, "とう", true, None, DRAFT_LIMIT);
        let resumed = f.suspend();
        assert!(!resumed.composing());
        assert_eq!(resumed.text, "one\ntwo");
        assert_eq!(resumed.range(), 7..7);
    }

    #[test]
    fn paste_rejects_files_and_mixed_items() {
        let mut paths = gpui::ExternalPaths(Default::default());
        paths.0.push("unrelated".into());
        let mut item = ClipboardItem::from(ClipboardEntry::ExternalPaths(paths));
        assert_eq!(plain_text(&item), None);
        item.entries.push(String::from("explicit").into());
        assert_eq!(plain_text(&item), None);
        let text = ClipboardItem::new_string_with_metadata("a\n東京".into(), "private".into());
        assert_eq!(plain_text(&text), Some("a\n東京"));
    }
}
