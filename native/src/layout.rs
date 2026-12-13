//! GPUI layout primitives. Coordinates and lengths use device independent pixels.
use gpui::{Div, ElementId, Stateful, div, prelude::*, px};

pub fn grid(columns: usize, gap: f32) -> Div {
    div()
        .grid()
        .grid_cols(columns.max(1).min(u16::MAX as usize) as u16)
        .gap(px(gap))
}
pub fn canvas() -> Div {
    div().relative()
}
pub fn canvas_item(left: f32, top: f32) -> Div {
    div().absolute().left(px(left)).top(px(top))
}
pub fn scroll_viewer(id: impl Into<ElementId>) -> Stateful<Div> {
    div().id(id).overflow_y_scroll().size_full()
}
pub fn content_presenter(content: impl IntoElement) -> Div {
    div().child(content)
}
pub fn rectangle(width: f32, height: f32, color: u32) -> Div {
    div().w(px(width)).h(px(height)).bg(gpui::rgba(color))
}
pub fn ellipse(width: f32, height: f32, color: u32) -> Div {
    rectangle(width, height, color).rounded_full()
}
pub fn separator(color: u32) -> Div {
    div().w_full().h(px(1.)).bg(gpui::rgba(color))
}
