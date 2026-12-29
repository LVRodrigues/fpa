use std::ops::Range;

use gpui::prelude::FluentBuilder;
use gpui::{
    Bounds, ClipboardItem, Context, CursorStyle, ElementInputHandler, EntityInputHandler,
    FocusHandle, HighlightStyle, InteractiveElement, IntoElement, KeyDownEvent, MouseButton,
    ParentElement, Pixels, Point, Render, ScrollHandle, StatefulInteractiveElement, Styled,
    StyledText, TextLayout, UTF16Selection, Window, canvas, div, fill, px, rgb, size,
};
use unicode_segmentation::UnicodeSegmentation;

pub(super) struct Field {
    pub(super) value: String,
    pub(super) focus: FocusHandle,
    multiline: bool,
    placeholder: &'static str,
    anchor: usize,
    caret: usize,
    marked: Option<Range<usize>>,
    layout: Option<TextLayout>,
    scroll: ScrollHandle,
    reveal_caret: bool,
}

impl Field {
    pub(super) fn new(placeholder: &'static str, multiline: bool, cx: &mut Context<Self>) -> Self {
        Self {
            value: String::new(),
            focus: cx.focus_handle().tab_stop(true),
            multiline,
            placeholder,
            anchor: 0,
            caret: 0,
            marked: None,
            layout: None,
            scroll: ScrollHandle::new(),
            reveal_caret: false,
        }
    }

    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.caret)..self.anchor.max(self.caret)
    }

    fn move_to(
        &mut self,
        offset: usize,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !extend {
            self.anchor = offset;
        }
        self.caret = offset;
        self.marked = None;
        self.reveal_caret = true;
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn replace(
        &mut self,
        range: Range<usize>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut text = text.replace("\r\n", "\n").replace('\r', "\n");
        if !self.multiline {
            text = text.replace('\n', " ");
        }
        self.value.replace_range(range.clone(), &text);
        self.caret = range.start + text.len();
        self.anchor = self.caret;
        self.marked = None;
        self.reveal_caret = true;
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        let extend = stroke.modifiers.shift;
        let range = self.selection();
        if stroke.modifiers.control || stroke.modifiers.platform {
            match stroke.key.as_str() {
                "a" => {
                    self.anchor = 0;
                    self.move_to(self.value.len(), true, window, cx);
                }
                "c" | "x" if !range.is_empty() => {
                    cx.write_to_clipboard(ClipboardItem::new_string(
                        self.value[range.clone()].to_owned(),
                    ));
                    if stroke.key == "x" {
                        self.replace(range, "", window, cx);
                    }
                }
                "v" => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        self.replace(range, &text, window, cx);
                    }
                }
                _ => return,
            }
        } else {
            let previous = self.value[..self.caret]
                .grapheme_indices(true)
                .next_back()
                .map_or(0, |(i, _)| i);
            let next = self.caret
                + self.value[self.caret..]
                    .graphemes(true)
                    .next()
                    .map_or(0, str::len);
            match stroke.key.as_str() {
                "backspace" | "delete" => {
                    let range = if !range.is_empty() {
                        range
                    } else if stroke.key == "backspace" {
                        previous..self.caret
                    } else {
                        self.caret..next
                    };
                    self.replace(range, "", window, cx);
                }
                "enter" if self.multiline => self.replace(range, "\n", window, cx),
                "left" | "right" | "up" | "down" | "home" | "end" => {
                    let offset = match stroke.key.as_str() {
                        "left" if !extend && !range.is_empty() => range.start,
                        "right" if !extend && !range.is_empty() => range.end,
                        "left" => previous,
                        "right" => next,
                        "home" => self.value[..self.caret].rfind('\n').map_or(0, |i| i + 1),
                        "end" => self.value[self.caret..]
                            .find('\n')
                            .map_or(self.value.len(), |i| self.caret + i),
                        direction => {
                            let Some(layout) = self.layout.as_ref() else {
                                return;
                            };
                            let Some(mut position) = layout.position_for_index(self.caret) else {
                                return;
                            };
                            let height = layout.line_height();
                            position.y += if direction == "up" {
                                -height / 2.0
                            } else {
                                height * 1.5
                            };
                            self.index_at(position)
                        }
                    };
                    self.move_to(offset, extend, window, cx);
                }
                _ => return,
            }
        }
        cx.stop_propagation();
    }

    fn index_at(&self, position: Point<Pixels>) -> usize {
        let Some(layout) = &self.layout else { return 0 };
        layout
            .index_for_position(position)
            .unwrap_or_else(|index| index)
            .min(self.value.len())
    }

    fn byte_index(&self, utf16: usize) -> usize {
        let mut units = 0;
        for (index, ch) in self.value.char_indices() {
            if units >= utf16 {
                return index;
            }
            units += ch.len_utf16();
        }
        self.value.len()
    }

    fn utf16_range(&self, range: Range<usize>) -> Range<usize> {
        self.value[..range.start].encode_utf16().count()
            ..self.value[..range.end].encode_utf16().count()
    }
}

impl EntityInputHandler for Field {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.byte_index(range.start)..self.byte_index(range.end);
        *adjusted = Some(self.utf16_range(range.clone()));
        Some(self.value[range].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.utf16_range(self.selection()),
            reversed: self.caret < self.anchor,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.clone().map(|range| self.utf16_range(range))
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range
            .map(|r| self.byte_index(r.start)..self.byte_index(r.end))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection());
        self.replace(range, text, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selection: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace_text_in_range(range, text, window, cx);
        if !text.is_empty() {
            let start = self.caret - text.len();
            self.marked = Some(start..self.caret);
            if let Some(selection) = selection {
                let offset = self.value[..start].encode_utf16().count();
                self.anchor = self.byte_index(offset + selection.start);
                self.caret = self.byte_index(offset + selection.end);
            }
        }
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.layout.as_ref()?;
        let origin = layout.position_for_index(self.byte_index(range.start))?;
        Some(Bounds::new(origin, size(px(1.0), layout.line_height())))
    }

    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.value[..self.index_at(position)].encode_utf16().count())
    }
}

impl Render for Field {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focused = self.focus.is_focused(window);
        let empty = self.value.is_empty();
        let text = if empty {
            self.placeholder.to_owned()
        } else {
            self.value.clone()
        };
        let highlight = HighlightStyle {
            background_color: Some(rgb(0xf8e9c3).into()),
            ..Default::default()
        };
        let text = StyledText::new(text).with_highlights([(self.selection(), highlight)]);
        let layout = text.layout().clone();
        self.layout = Some(layout.clone());
        let entity = cx.entity();
        let focus = self.focus.clone();
        let caret = self.caret;
        let scroll = self.scroll.clone();
        let reveal = std::mem::take(&mut self.reveal_caret);
        div()
            .id("field")
            .track_focus(&self.focus)
            .track_scroll(&self.scroll)
            .overflow_scroll()
            .cursor(CursorStyle::IBeam)
            .bg(rgb(0xffffff))
            .rounded_md()
            .border_1()
            .border_color(rgb(0xd4d4cf))
            .focus(|style| style.border_color(rgb(0xb7790e)))
            .text_size(px(14.0))
            .line_height(px(21.0))
            .when(self.multiline, |field| field.flex_1().min_h_0())
            .when(!self.multiline, |field| {
                field.h(px(39.0)).whitespace_nowrap()
            })
            .px_3()
            .py_2()
            .when(empty, |field| field.text_color(rgb(0x777773)))
            .on_key_down(cx.listener(Self::key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|field, event: &gpui::MouseDownEvent, window, cx| {
                    field.move_to(
                        field.index_at(event.position),
                        event.modifiers.shift,
                        window,
                        cx,
                    );
                }),
            )
            .on_mouse_move(
                cx.listener(|field, event: &gpui::MouseMoveEvent, window, cx| {
                    if event.pressed_button == Some(MouseButton::Left)
                        && field.focus.is_focused(window)
                    {
                        field.move_to(field.index_at(event.position), true, window, cx);
                    }
                }),
            )
            .child(text)
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, cx| {
                        if !focused {
                            return;
                        }
                        window.handle_input(&focus, ElementInputHandler::new(bounds, entity), cx);
                        let Some(origin) = layout.position_for_index(caret) else {
                            return;
                        };
                        let height = layout.line_height();
                        window.paint_quad(fill(
                            Bounds::new(origin, size(px(1.5), height)),
                            rgb(0x292927),
                        ));
                        if reveal {
                            let viewport = scroll.bounds();
                            let mut offset = scroll.offset();
                            offset.y += (viewport.top() - origin.y).max(px(0.0))
                                - (origin.y + height - viewport.bottom()).max(px(0.0));
                            offset.x += (viewport.left() - origin.x).max(px(0.0))
                                - (origin.x + px(2.0) - viewport.right()).max(px(0.0));
                            if offset != scroll.offset() {
                                scroll.set_offset(offset);
                                window.refresh();
                            }
                        }
                    },
                )
                .absolute()
                .size_full(),
            )
    }
}
