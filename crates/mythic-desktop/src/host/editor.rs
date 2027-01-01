// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

//! Both files are verbatim snapshots at the tested revision. No live checkout
//! path, query text or draft can select a different byte source.
use super::*;
use gpui::{HighlightStyle, ListHorizontalSizingBehavior, uniform_list};
use std::ops::Range;
use workspace::tool;

pub(super) const TESTED: &str = "45dfad242b47992bb64f2c3cf4f8c64916837e41";
pub(super) const INTRODUCED: &str = "375677b8af2ef54ad51ea9f5b8d2738425528209";
pub(super) const RUN: &str = "cargo test --offline --manifest-path crates/mythic-revocation/Cargo.toml \
    --all-features --locked --test revocation -- --test-threads=1";
pub(super) const PASSED: &str = include_str!("recording/passed.txt");

pub(super) struct Book {
    test: Vec<&'static str>,
    gate: Vec<&'static str>,
    widest: [usize; 2],
    pub symbols: Vec<(&'static str, Source)>,
}

impl Book {
    pub fn new() -> Self {
        let mut book = Self {
            test: include_str!("recording/revocation.rs.txt")
                .lines()
                .collect(),
            gate: include_str!("recording/lib.rs.txt").lines().collect(),
            symbols: Vec::new(),
            widest: [0; 2],
        };
        for (file, lines) in [(File::Test, &book.test), (File::Gate, &book.gate)] {
            // GPUI measures the first item by default. Use the widest source
            // line so the right edge of a long assertion remains reachable.
            book.widest[file as usize] = lines
                .iter()
                .enumerate()
                .max_by_key(|(_, s)| s.len())
                .map_or(0, |(i, _)| i);
            for (i, line) in lines.iter().enumerate() {
                let mut words = line.split_whitespace().skip_while(|s| s.starts_with("pub"));
                if let Some("fn" | "struct" | "enum") = words.next()
                    && let Some(name) = words.next().and_then(|s| s.split(['(', '<', '{']).next())
                {
                    book.symbols.push((name, Source { file, line: i + 1 }));
                }
            }
        }
        book
    }
    pub fn lines(&self, file: File) -> &[&'static str] {
        match file {
            File::Test => &self.test,
            File::Gate => &self.gate,
        }
    }
    pub fn excerpt(&self, file: File, range: Range<usize>) -> String {
        range
            .filter_map(|n| self.lines(file).get(n - 1).map(|s| format!("{n:3}  {s}")))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn tokens(line: &str) -> impl Iterator<Item = (Range<usize>, HighlightStyle)> + '_ {
    let mut cursor = 0;
    std::iter::from_fn(move || {
        let bytes = line.as_bytes();
        while cursor < bytes.len() {
            let start = cursor;
            let first = bytes[start];
            cursor += 1;
            let mut style = HighlightStyle::default();
            let color = if first == b'/' && bytes.get(cursor) == Some(&b'/') {
                cursor = bytes.len();
                style.font_style = Some(gpui::FontStyle::Italic);
                0x707074
            } else if first == b'"' {
                while cursor < bytes.len() {
                    let c = bytes[cursor];
                    cursor += 1;
                    if c == b'"' && bytes[cursor - 2] != b'\\' {
                        break;
                    }
                }
                0x515154
            } else if first.is_ascii_alphanumeric() || first == b'_' {
                while bytes
                    .get(cursor)
                    .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
                {
                    cursor += 1;
                }
                if bytes.get(cursor) == Some(&b'!') {
                    cursor += 1;
                }
                match &line[start..cursor] {
                    "fn" | "pub" | "use" | "as" | "impl" | "mut" | "let" | "if" | "else"
                    | "self" | "while" | "for" | "in" | "loop" | "match" | "return" | "const"
                    | "struct" | "enum" | "true" | "false" | "type" | "mod" | "move" => {
                        style.font_weight = Some(EMPHASIS);
                        TEXT
                    }
                    _ if first.is_ascii_digit() => {
                        style.font_weight = Some(EMPHASIS);
                        TEXT
                    }
                    _ if first.is_ascii_uppercase() => 0x39393c,
                    _ if bytes.get(cursor) == Some(&b'(') => 0x49494c,
                    _ => continue,
                }
            } else {
                continue;
            };
            return Some((
                start..cursor,
                HighlightStyle {
                    color: Some(rgb(color).into()),
                    ..style
                },
            ));
        }
        None
    })
}

pub(super) struct Viewport {
    unwrapped: gpui::Point<gpui::Pixels>,
    wrapped: Option<gpui::ListOffset>,
    output: gpui::Point<gpui::Pixels>,
}

impl FoundationView {
    pub(super) fn viewport(&self) -> Viewport {
        Viewport {
            unwrapped: self.scroll.0.borrow().base_handle.offset(),
            wrapped: self.split.wrap.then(|| self.wrapped.logical_scroll_top()),
            output: self.output_scroll.offset(),
        }
    }

    pub(super) fn restore(&mut self, viewport: Viewport) {
        self.split.wrap = viewport.wrapped.is_some();
        if let Some(position) = viewport.wrapped {
            self.wrapped
                .reset(self.book.lines(self.review.source.file).len());
            self.wrapped.scroll_to(position);
        } else {
            let mut list = self.scroll.0.borrow_mut();
            list.deferred_scroll_to_item = None;
            list.base_handle.set_offset(viewport.unwrapped);
        }
        self.output_scroll.set_offset(viewport.output);
    }

    pub(super) fn reveal(&mut self, w: &Window) {
        let src = self.review.source;
        if self.split.wrap {
            let count = self.book.lines(src.file).len();
            if count != self.wrapped.item_count() {
                self.wrapped.reset(count);
            }
            self.wrapped.scroll_to(gpui::ListOffset {
                item_ix: src.line - 1,
                offset_in_item: px(0.),
            });
        } else {
            self.scroll
                .0
                .borrow()
                .base_handle
                .set_offset(Default::default());
            // Align to a whole line and leave slightly more context below the assertion.
            let layout = Layout::new(&self.split, w);
            let chrome = layout.bar + layout.tab + 28. + 24. + if self.edited() { 27. } else { 0. };
            let height = (f32::from(w.viewport_size().height) - chrome).max(0.);
            let before = (height * 0.45 / layout.line).round() as usize;
            self.scroll
                .scroll_to_item_strict((src.line - 1).saturating_sub(before), ScrollStrategy::Top);
        }
    }

    pub(super) fn editor(&self, layout: Layout, cx: &Context<Self>) -> Div {
        let source = self.review.source;
        let output = self.review.output;
        let (symbol, target) = self
            .book
            .symbols
            .iter()
            .rev()
            .find(|(_, s)| s.file == source.file && s.line <= source.line)
            .copied()
            .unwrap_or(("module", Source { line: 1, ..source }));
        let width = layout.editor_width;
        let tab = |name: &'static str, icon: Icon, action, selected| {
            control(name, name, action, cx)
                .rounded_none()
                .h_full()
                .gap(px(6.))
                .px(px(if width < 480. { 5. } else { 10. }))
                .text_size(px(if width < 410. { 11. } else { 12. }))
                .border_r_1()
                .border_color(self.edge())
                .aria_selected(selected)
                .when(selected, |b| {
                    b.bg(rgb(PAPER)).font_weight(EMPHASIS).child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .w_full()
                            .h(px(2.))
                            .bg(rgb(TEXT)),
                    )
                })
                .when(!selected, |b| b.text_color(self.secondary()))
                .when(width > 410., |b| b.child(icon.draw()))
                .child(name)
        };
        let tabs = row()
            .w_full()
            .h(px(layout.tab))
            .flex_none()
            .bg(rgb(BASE))
            .pr(px(5.))
            .border_b_1()
            .border_color(self.edge())
            .child(tab(
                "revocation.rs",
                Icon::Braces,
                Action::Follow(File::Test),
                !output && source.file == File::Test,
            ))
            .child(tab(
                "lib.rs",
                Icon::Braces,
                Action::Follow(File::Gate),
                !output && source.file == File::Gate,
            ))
            .child(tab("Output", Icon::Terminal, Action::Output, output))
            .child(div().flex_1())
            .when(!output, |d| {
                d.child(
                    tool(
                        "pin",
                        if self.review.pinned {
                            "Resume following selection"
                        } else {
                            "Pin source position"
                        },
                        Icon::Pin,
                        Action::Pin,
                        cx,
                    )
                    .aria_selected(self.review.pinned)
                    .when(self.review.pinned, |b| b.bg(rgb(SELECTED))),
                )
                .child(
                    tool("wrap", "Wrap lines", Icon::Wrap, Action::Wrap, cx)
                        .aria_selected(self.split.wrap)
                        .when(self.split.wrap, |b| b.bg(rgb(SELECTED))),
                )
            })
            .when(width > 390., |d| {
                d.child(
                    tool("max", "Focus editor", Icon::Expand, Action::Expand, cx)
                        .aria_selected(self.split.max)
                        .when(self.split.max, |b| b.bg(rgb(SELECTED))),
                )
            });
        let path = if output {
            "cargo test"
        } else {
            match source.file {
                File::Test => "tests/revocation.rs",
                File::Gate => "src/lib.rs",
            }
        };
        let crumb = row()
            .px(px(12.))
            .h(px(28.))
            .flex_none()
            .border_b_1()
            .border_color(self.edge())
            .text_size(px(11.5))
            .gap(px(5.))
            .text_color(self.secondary())
            .when(width > 550., |d| {
                d.child("mythic-revocation")
                    .child(Icon::Next.draw().size(px(11.)))
            })
            .child(path)
            .child(Icon::Next.draw().size(px(11.)))
            .child(
                control(
                    "symbol",
                    if output { "18 passed" } else { symbol },
                    if output {
                        Action::Open(Panel::Checks)
                    } else {
                        Action::Go(target)
                    },
                    cx,
                )
                .flex_shrink_1()
                .min_w_0()
                .px(px(3.))
                .text_size(px(11.5))
                .child(Icon::Function.draw().size(px(13.)))
                .child(div().truncate().child(if output {
                    "18 passed"
                } else {
                    symbol
                })),
            )
            .child(div().flex_1())
            .when(!output && width > 390., |d| {
                d.child(
                    button(
                        "line",
                        format!("Line {}", source.line),
                        Action::Find(":"),
                        cx,
                    )
                    .px(px(2.))
                    .text_size(px(11.5))
                    .child(label(LINE_KEY).text_size(px(10.5))),
                )
            });
        let height = layout.line;
        let mut content = column()
            .id("source")
            .role(Role::Code)
            .aria_label(if output {
                "Recorded test output at 45dfad2".to_owned()
            } else {
                let source = self.review.source;
                let file = if source.file == File::Test {
                    "revocation.rs"
                } else {
                    "lib.rs"
                };
                format!("{file}, line {}, tested at 45dfad2", source.line)
            })
            .track_focus(&self.code)
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .font_family(MONO)
            .text_size(px(if width <= 550. { 12. } else { 13. }))
            .line_height(px(height))
            .focus_visible(|s| s.border_1().border_color(rgb(BLUE)));
        if output {
            content = content
                .overflow_y_scroll()
                .track_scroll(&self.output_scroll)
                .p(px(12.))
                .gap(px(4.))
                .child(div().font_weight(EMPHASIS).child("Test output"))
                .child(label(format!("Recorded at {TESTED}")))
                .child(label(RUN))
                .children(PASSED.lines().filter_map(|name| {
                    let (_, anchor) = self
                        .book
                        .symbols
                        .iter()
                        .find(|(n, s)| *n == name && s.file == File::Test)?;
                    Some(
                        control(name, name, Action::Go(*anchor), cx)
                            .justify_start()
                            .h_auto()
                            .child(Icon::Check.draw())
                            .child(div().flex_1().min_w_0().child(name)),
                    )
                }))
                .child("18 passed · 0 failed · 4.28 s · macOS arm64");
        } else {
            let count = self.book.lines(source.file).len();
            let available = layout.editor_width;
            if self.split.wrap {
                content = content.child(
                    gpui::list(
                        self.wrapped.clone(),
                        cx.processor(move |view, index: usize, _, cx| {
                            view.line_row(index, available, height, cx)
                                .into_any_element()
                        }),
                    )
                    .size_full(),
                );
            } else {
                let list = uniform_list(
                    "recorded-lines",
                    count,
                    cx.processor(move |view, range: Range<usize>, _, cx| {
                        range
                            .map(|index| view.line_row(index, available, height, cx))
                            .collect::<Vec<_>>()
                    }),
                )
                .with_width_from_item(Some(self.book.widest[source.file as usize]))
                .track_scroll(&self.scroll)
                .size_full()
                .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained);
                content = content.child(list);
            }
        }
        column()
            .bg(rgb(PAPER))
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(tabs)
            .when(self.edited(), |d| {
                d.child(
                    row()
                        .id("notice")
                        .role(Role::Status)
                        .aria_label("Viewing 45dfad2. Simulated edit has no matching test.")
                        .bg(rgb(BASE))
                        .px(px(12.))
                        .gap(px(7.))
                        .flex_none()
                        .border_b_1()
                        .border_color(self.edge())
                        .child(Icon::Alert.draw())
                        .child(
                            div()
                                .flex_1()
                                .child("Viewing 45dfad2 · Simulated edit has no matching test."),
                        )
                        .child(
                            button("review-change", "Review edit", Action::Edit, cx)
                                .text_color(rgb(BLUE))
                                .child(Icon::Right.draw()),
                        ),
                )
            })
            .child(crumb)
            .child(content)
    }
    fn line_row(&self, index: usize, available: f32, height: f32, cx: &Context<Self>) -> Div {
        let source = self.review.source;
        let file = source.file;
        let Some(&text) = self.book.lines(file).get(index) else {
            return div();
        };
        let n = index + 1;
        let active = source.line == n
            || match (file, source.line) {
                (File::Test, 455 | 464) | (File::Gate, 376) => n == source.line + 1,
                (File::Gate, 379) => n == 378,
                _ => false,
            };
        let gutter = button(
            ("line", n),
            n.to_string(),
            Action::Go(Source { file, line: n }),
            cx,
        )
        .aria_label(format!("Line {n}. {text}"))
        .aria_selected(n == source.line)
        .tab_stop(false)
        .rounded_none()
        .w(px(if available <= 550. { 39. } else { 49. }))
        .h(px(height))
        .justify_end()
        .text_size(px(11.5))
        .text_color(rgb(0x707074))
        .when(active, |b| b.text_color(rgb(TEXT)).font_weight(EMPHASIS));
        let code = StyledText::new(text).with_highlights(tokens(text));
        row()
            .items_start()
            .min_h(px(height))
            .gap(px(3.))
            .border_l_2()
            .border_color(gpui::transparent_black())
            .when(active, |d| d.bg(rgb(HOVER)).border_color(rgb(TEXT)))
            .child(gutter)
            .map(|d| {
                if self.split.wrap {
                    d.w_full().child(div().flex_1().min_w_0().child(code))
                } else {
                    d.h(px(height)).min_w(px(available)).child(code)
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_passed_test_resolves_to_the_recorded_source() {
        let book = Book::new();
        assert_eq!(PASSED.lines().count(), 18);
        for name in PASSED.lines() {
            assert!(
                book.symbols
                    .iter()
                    .any(|(n, s)| *n == name && s.file == File::Test)
            );
        }
        assert!(book.lines(File::Gate)[375].contains("evidence.verified"));
        assert!(book.lines(File::Test)[454].contains("Containment::Unconfirmed"));
    }
}
