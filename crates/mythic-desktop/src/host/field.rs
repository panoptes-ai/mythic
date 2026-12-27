// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Small window-local input surface for the replay. Native ranges are UTF-16,
//! internal endpoints always fall on UTF-8 scalar boundaries.
use super::*;
use gpui::Pixels;
use gpui::{
    ElementInputHandler, EntityInputHandler, HighlightStyle, Point, TextLayout, UTF16Selection,
    canvas, fill, point,
};
use std::ops::Range;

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

#[derive(Default)]
pub(super) struct Field {
    pub text: String,
    anchor: usize,
    cursor: usize,
    marked: Option<Range<usize>>,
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

    pub fn end(&mut self) {
        self.move_cursor("end", false);
    }
    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.cursor = self.text.len();
    }

    pub fn suspend(mut self) -> Self {
        self.marked = None;
        self.layout = None;
        self.dragging = false;
        self
    }

    pub fn composing(&self) -> bool {
        self.marked.is_some()
    }

    fn replace(
        &mut self,
        range: Option<Range<usize>>,
        value: &str,
        mark: bool,
        selected: Option<Range<usize>>,
        limit: usize,
    ) {
        let old = range
            .map(|r| bytes(&self.text, r))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.range());
        let left = self.text.encode_utf16().count() - self.text[old.clone()].encode_utf16().count();
        if value.len() > limit * 3 || left + value.encode_utf16().count() > limit {
            self.limit_hit = true;
            return;
        }
        self.limit_hit = false;
        self.text.replace_range(old.clone(), value);
        self.marked = (mark && !value.is_empty()).then_some(old.start..old.start + value.len());
        let range = selected
            .map(|r| bytes(value, r))
            .unwrap_or(value.len()..value.len());
        self.anchor = old.start + range.start;
        self.cursor = old.start + range.end;
        self.reveal = true;
        self.layout = None;
    }

    fn hit(&self, pos: Point<Pixels>) -> Option<usize> {
        let idx = self
            .layout
            .as_ref()?
            .index_for_position(pos)
            .unwrap_or_else(|i| i);
        Some(self.text.floor_char_boundary(idx.min(self.text.len())))
    }

    fn move_cursor(&mut self, key: &str, shift: bool) {
        self.reveal = true;
        let selection = self.range();
        self.cursor = match key {
            "home" => 0,
            "end" => self.text.len(),
            "left" if !shift && !selection.is_empty() => selection.start,
            "right" if !shift && !selection.is_empty() => selection.end,
            "left" => self.text.floor_char_boundary(self.cursor.saturating_sub(1)),
            "right" => self
                .text
                .ceil_char_boundary((self.cursor + 1).min(self.text.len())),
            _ => self.cursor,
        };
        if !shift {
            self.anchor = self.cursor;
        }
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
        let command = key.modifiers.platform || key.modifiers.control;
        let editable = self.panel != Some(Panel::Brief);
        if self.field.composing() {
            return false;
        }
        match key.key.as_str() {
            "a" if command => self.field.select_all(),
            "c" | "x" if command => {
                let selected = &self.field.text[self.field.range()];
                if !selected.is_empty() {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(selected.to_owned()));
                    if editable && key.key == "x" {
                        self.replace_text_in_range(None, "", window, cx);
                    }
                }
            }
            "v" if command && editable => {
                if let Some(item) = cx.read_from_clipboard() {
                    self.paste(item, window, cx);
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
                self.replace_text_in_range(None, "", window, cx);
            }
            "enter" if self.panel == Some(Panel::Draft) => {
                self.replace_text_in_range(None, "\n", window, cx)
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
        let highlight = field.marked.clone().unwrap_or(selection.clone());
        // Trailing space gives an empty final line a hit target and a caret.
        let text = StyledText::new(format!("{} ", field.text)).with_highlights([(
            highlight,
            HighlightStyle {
                background_color: Some(rgb(0xcddaff).into()),
                ..Default::default()
            },
        )]);
        let layout = text.layout().clone();
        let view = cx.entity();
        let handle = self.input.clone();
        let cursor = field.cursor;
        let scroll = field.scroll.clone();
        let show_cursor = selection.is_empty();
        let reveal = field.reveal;
        div()
            .id("field")
            .role(if self.panel == Some(Panel::Palette) {
                Role::TextInput
            } else {
                Role::MultilineTextInput
            })
            .aria_label(name)
            .when(self.panel == Some(Panel::Palette), |d| {
                d.aria_placeholder(name)
            })
            .track_focus(&self.input)
            .tab_stop(true)
            .focus(|s| s.border_color(rgb(BLUE)))
            .border_1()
            .border_color(rgb(LINE))
            .rounded_md()
            .when(self.panel == Some(Panel::Palette), |d| {
                d.border_color(gpui::transparent_black())
            })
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
                        field.text.is_empty() && self.panel == Some(Panel::Palette),
                        |d| d.child(label(name).absolute().left(px(3.)).w_full().truncate()),
                    )
                    .child(text)
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, cx| {
                                window.handle_input(
                                    &handle,
                                    ElementInputHandler::new(bounds, view.clone()),
                                    cx,
                                );
                                if show_cursor
                                    && handle.is_focused(window)
                                    && let Some(pos) = layout.position_for_index(cursor)
                                {
                                    window.paint_quad(fill(
                                        Bounds::new(pos, size(px(1.5), px(18.))),
                                        rgb(BLUE),
                                    ));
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
            Some(Panel::Palette) => 100,
            Some(Panel::Draft) => 1200,
            _ => return,
        };
        if !self.input.is_focused(window) {
            return;
        }
        self.field.replace(range, text, mark, selected, limit);
        if self.panel == Some(Panel::Palette) {
            self.filter();
        }
        window.notify_text_input_changed(&self.input);
        cx.notify();
    }
}

impl EntityInputHandler for FoundationView {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let r = bytes(&self.field.text, range);
        *actual = Some(self.field.utf16(r.clone()));
        Some(self.field.text[r].to_owned())
    }
    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.field.utf16(self.field.range()),
            reversed: self.field.anchor > self.field.cursor,
        })
    }
    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let r = bytes(&self.field.text, range);
        self.field.anchor = r.start;
        self.field.cursor = r.end;
        w.notify_text_selection_changed(&self.input);
        cx.notify();
    }
    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.field.text.encode_utf16().count())
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.field.marked.clone().map(|r| self.field.utf16(r))
    }
    fn unmark_text(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.field.marked = None;
        w.notify_text_input_changed(&self.input);
        cx.notify();
    }
    fn replace_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        s: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(r, s, false, None, w, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        r: Option<Range<usize>>,
        s: &str,
        sel: Option<Range<usize>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.edit(r, s, true, sel, w, cx);
    }
    fn bounds_for_range(
        &mut self,
        r: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let start = bytes(&self.field.text, r).start;
        Some(Bounds::new(
            self.field.layout.as_ref()?.position_for_index(start)?,
            size(px(1.), px(20.)),
        ))
    }
    fn character_index_for_point(
        &mut self,
        p: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.field.units(self.field.hit(p)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn composition_offsets_are_relative_and_surrogates_stay_whole() {
        let mut f = Field::new("🦀z".into());
        f.replace(Some(2..3), "東京", true, Some(1..2), 1200);
        assert_eq!(f.utf16(f.range()), 3..4);
        f.replace(None, "京", false, None, 1200);
        assert_eq!(f.text, "🦀京");
        f.replace(Some(1..usize::MAX), "x", false, None, 1200);
        assert_eq!(f.text, "x");
    }
    #[test]
    fn overflow_preserves_the_previous_draft() {
        let mut f = Field::new("🦀".repeat(600));
        f.replace(None, "a", false, None, 1200);
        assert!(f.limit_hit);
        assert_eq!(f.text.encode_utf16().count(), 1200);
    }
}
