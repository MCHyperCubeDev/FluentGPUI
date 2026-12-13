//! Mouse-driven vector ink. Pen pressure and Windows Ink recognition are pending.
use gpui::{
    App, Bounds, Context, Entity, MouseButton, PathBuilder, Pixels, Point, Window, canvas, div,
    point, prelude::*, px, rgba,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Debug)]
pub struct Stroke {
    pub points: Vec<Point<Pixels>>,
    pub color: u32,
    pub width: f32,
}
pub struct InkCanvas {
    strokes: Vec<Stroke>,
    redo: Vec<Stroke>,
    drawing: bool,
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    color: u32,
    width: f32,
}
impl Default for InkCanvas {
    fn default() -> Self {
        Self {
            strokes: Vec::new(),
            redo: Vec::new(),
            drawing: false,
            bounds: Rc::new(Cell::new(None)),
            color: 0x005fb8ff,
            width: 3.,
        }
    }
}
impl InkCanvas {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn strokes(&self) -> &[Stroke] {
        &self.strokes
    }
    pub fn set_pen(&mut self, color: u32, width: f32, cx: &mut Context<Self>) {
        if width.is_finite() && width > 0. {
            self.color = color;
            self.width = width;
            cx.notify();
        }
    }
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.strokes.clear();
        self.redo.clear();
        self.drawing = false;
        cx.notify();
    }
    pub fn undo(&mut self, cx: &mut Context<Self>) {
        self.drawing = false;
        if let Some(stroke) = self.strokes.pop() {
            self.redo.push(stroke);
        }
        cx.notify();
    }
    pub fn redo(&mut self, cx: &mut Context<Self>) {
        self.drawing = false;
        if let Some(stroke) = self.redo.pop() {
            self.strokes.push(stroke);
        }
        cx.notify();
    }
}
impl Render for InkCanvas {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bounds = self.bounds.clone();
        let strokes = self.strokes.clone();
        div()
            .id("ink")
            .w_full()
            .h(px(260.))
            .relative()
            .overflow_hidden()
            .bg(rgba(0xffffffff))
            .border_1()
            .border_color(rgba(0x80808080))
            .child(
                canvas(
                    move |area, _, _| {
                        bounds.set(Some(area));
                    },
                    move |area, _, window, _| {
                        for stroke in strokes {
                            let Some(first) = stroke.points.first() else {
                                continue;
                            };
                            let mut path = PathBuilder::stroke(px(stroke.width));
                            path.move_to(*first + area.origin);
                            if stroke.points.len() == 1 {
                                path.line_to(*first + area.origin + point(px(0.1), px(0.)));
                            }
                            for position in &stroke.points[1..] {
                                path.line_to(*position + area.origin);
                            }
                            if let Ok(path) = path.build() {
                                window.paint_path(path, rgba(stroke.color));
                            }
                        }
                    },
                )
                .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, event: &gpui::MouseDownEvent, _, cx| {
                    if let Some(bounds) = view.bounds.get() {
                        view.redo.clear();
                        view.drawing = true;
                        view.strokes.push(Stroke {
                            points: vec![event.position - bounds.origin],
                            color: view.color,
                            width: view.width,
                        });
                        cx.notify();
                    }
                }),
            )
            .on_mouse_move(cx.listener(|view, event: &gpui::MouseMoveEvent, _, cx| {
                if view.drawing && event.pressed_button == Some(MouseButton::Left) {
                    if let (Some(bounds), Some(stroke)) =
                        (view.bounds.get(), view.strokes.last_mut())
                    {
                        stroke.points.push(event.position - bounds.origin);
                        cx.notify();
                    }
                } else {
                    view.drawing = false;
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|view, _, _, _| view.drawing = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|view, _, _, _| view.drawing = false),
            )
    }
}

pub fn toolbar(state: &Entity<InkCanvas>) -> gpui::Div {
    use crate::controls::button::Button;
    let mut panel = crate::containers::command_bar();
    for (id, label, action) in [
        ("undo-ink", "撤销", 0),
        ("redo-ink", "重做", 1),
        ("clear-ink", "清空", 2),
    ] {
        let state = state.downgrade();
        panel = panel.child(
            Button::new(id)
                .label(label)
                .on_click(move |_, _, cx: &mut App| {
                    let _ = state.update(cx, |state, cx| match action {
                        0 => state.undo(cx),
                        1 => state.redo(cx),
                        _ => state.clear(cx),
                    });
                }),
        );
    }
    panel
}
