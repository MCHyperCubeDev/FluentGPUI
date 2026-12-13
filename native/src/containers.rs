//! Composable containers and command surfaces.
use crate::controls::button::{Button, ButtonVariants};
use crate::{Orientation, Theme, stack_panel};
use gpui::{App, Div, ElementId, SharedString, Window, div, prelude::*, px};

pub fn command_bar() -> Div {
    stack_panel(Orientation::Horizontal, 4.)
        .items_center()
        .flex_wrap()
}
pub fn info_bar_panel() -> Div {
    stack_panel(Orientation::Horizontal, 8.)
        .items_center()
        .flex_wrap()
}
pub fn layout_panel() -> Div {
    div().relative()
}
pub fn items_control(items: impl IntoIterator<Item = impl IntoElement>) -> Div {
    stack_panel(Orientation::Vertical, 0.).children(items)
}
pub fn grid_view(
    columns: usize,
    spacing: f32,
    items: impl IntoIterator<Item = impl IntoElement>,
) -> Div {
    crate::layout::grid(columns, spacing).children(items)
}
pub fn split_view(
    pane: impl IntoElement,
    content: impl IntoElement,
    pane_open: bool,
    pane_width: f32,
) -> Div {
    stack_panel(Orientation::Horizontal, 0.)
        .size_full()
        .when(pane_open, |s| {
            s.child(div().w(px(pane_width)).h_full().flex_none().child(pane))
        })
        .child(div().flex_1().min_w(px(0.)).h_full().child(content))
}
pub fn switch_presenter<T: PartialEq>(
    value: &T,
    cases: impl IntoIterator<Item = (T, gpui::AnyElement)>,
    fallback: gpui::AnyElement,
) -> gpui::AnyElement {
    cases
        .into_iter()
        .find_map(|(key, element)| if &key == value { Some(element) } else { None })
        .unwrap_or(fallback)
}

/// Split activation with independently focusable primary and secondary actions.
#[derive(IntoElement)]
pub struct SplitButton {
    scope: SharedString,
    label: SharedString,
    enabled: bool,
    checked: bool,
    primary: Option<Box<Click>>,
    secondary: Option<Box<Click>>,
}
type Click = dyn Fn(&gpui::ClickEvent, &mut Window, &mut App);
impl SplitButton {
    pub fn new(scope: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            scope: scope.into(),
            label: label.into(),
            enabled: true,
            checked: false,
            primary: None,
            secondary: None,
        }
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
    pub fn on_click(
        mut self,
        callback: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.primary = Some(Box::new(callback));
        self
    }
    pub fn on_secondary_click(
        mut self,
        callback: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.secondary = Some(Box::new(callback));
        self
    }
}
impl RenderOnce for SplitButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        use crate::controls::Disableable;
        let primary = Button::new(ElementId::Name(format!("{}/primary", self.scope).into()))
            .label(self.label)
            .disabled(!self.enabled);
        let primary = if self.checked {
            primary.primary()
        } else {
            primary
        };
        let secondary = Button::new(ElementId::Name(format!("{}/secondary", self.scope).into()))
            .label("▾")
            .disabled(!self.enabled);
        stack_panel(Orientation::Horizontal, 0.)
            .child(primary.when_some(self.primary, |b, cb| b.on_click(cb)))
            .child(secondary.when_some(self.secondary, |b, cb| b.on_click(cb)))
    }
}
pub fn teaching_tip(
    scope: impl Into<ElementId>,
    title: impl Into<SharedString>,
    message: impl Into<SharedString>,
) -> crate::controls::alert::Alert {
    crate::controls::alert::Alert::info(scope, message.into()).title(title)
}
pub fn theme_shadow(content: impl IntoElement) -> Div {
    div().shadow_lg().child(content)
}
pub fn page(theme: Theme, content: impl IntoElement) -> Div {
    theme.page().child(content)
}
