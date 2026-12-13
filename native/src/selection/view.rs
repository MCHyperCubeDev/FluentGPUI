//! GPUI adapters for source-derived state machines. Gesture/visual/a11y parity
//! is tracked separately from the headless state and event trace tests.
use super::{
    CheckBoxState, CheckedState, SelectionEvent, SwitchKey, ToggleButtonState, ToggleSwitchState,
};
use crate::Theme;
use gpui::{
    App, Context, EventEmitter, FocusHandle, Focusable, MouseButton, SharedString, Subscription,
    Window, div, prelude::*, px, rgba,
};
use gpui_component::ActiveTheme;

fn theme(cx: &App) -> Theme {
    if cx.theme().is_dark() {
        Theme::DARK
    } else {
        Theme::LIGHT
    }
}
fn publish<T: EventEmitter<SelectionEvent> + 'static>(
    events: Vec<SelectionEvent>,
    cx: &mut Context<T>,
) {
    for event in events {
        cx.emit(event);
    }
    cx.notify();
}
fn space(key: &str) -> bool {
    matches!(key, "space" | " ")
}
fn switch_key(key: &str) -> Option<SwitchKey> {
    Some(match key {
        "space" | " " => SwitchKey::Space,
        "left" => SwitchKey::Left,
        "right" => SwitchKey::Right,
        "up" => SwitchKey::Up,
        "down" => SwitchKey::Down,
        "home" => SwitchKey::Home,
        "end" => SwitchKey::End,
        _ => return None,
    })
}

pub struct CheckBox {
    state: CheckBoxState,
    label: SharedString,
    focus: FocusHandle,
    _blur: Subscription,
}
impl EventEmitter<SelectionEvent> for CheckBox {}
impl Focusable for CheckBox {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl CheckBox {
    pub fn new(
        label: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let blur = cx.on_blur(&focus, window, |view, _, cx| {
            view.state.blur();
            cx.notify()
        });
        Self {
            state: CheckBoxState::default(),
            label: label.into(),
            focus,
            _blur: blur,
        }
    }
    pub fn with_state(mut self, state: CheckBoxState) -> Self {
        self.state = state;
        self
    }
    pub fn state(&self) -> &CheckBoxState {
        &self.state
    }
    pub fn set_checked(&mut self, value: CheckedState, cx: &mut Context<Self>) {
        let events = self.state.set_checked(value);
        publish(events, cx)
    }
    pub fn set_enabled(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.state.set_enabled(enabled);
        cx.notify()
    }
    pub fn set_three_state(&mut self, value: bool, cx: &mut Context<Self>) {
        self.state.three_state = value;
        cx.notify()
    }
    pub fn set_tab_stop(&mut self, value: bool, cx: &mut Context<Self>) {
        self.state.tab_stop = value;
        cx.notify()
    }
    pub fn source_changed(&mut self, value: Option<CheckedState>, cx: &mut Context<Self>) {
        self.state.source_changed(value);
        cx.notify()
    }
}
impl Render for CheckBox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let on = self.state.value() == CheckedState::Checked || self.state.is_indeterminate();
        let glyph = if self.state.is_indeterminate() {
            "−"
        } else if on {
            "✓"
        } else {
            ""
        };
        let fill = if on {
            t.accent
        } else {
            if t == Theme::DARK {
                0x00000019
            } else {
                0x00000006
            }
        };
        let stroke = if on {
            t.accent
        } else if t == Theme::DARK {
            0xffffff8b
        } else {
            0x00000072
        };
        div()
            .id("checkbox")
            .track_focus(&self.focus)
            .tab_index(0)
            .tab_stop(self.state.enabled() && self.state.tab_stop)
            .flex()
            .items_center()
            .gap(px(8.))
            .min_w(px(120.))
            .min_h(px(32.))
            .text_size(px(14.))
            .text_color(rgba(t.text))
            .when(!self.state.enabled(), |s| s.opacity(0.45))
            .when(self.focus.is_focused(window), |s| {
                s.border_2().border_color(rgba(t.text)).rounded(px(2.))
            })
            .child(
                div()
                    .size(px(20.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_1()
                    .rounded(px(4.))
                    .border_color(rgba(stroke))
                    .bg(rgba(fill))
                    .text_color(rgba(t.on_accent))
                    .child(glyph),
            )
            .child(self.label.clone())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _, window, cx| {
                    if view.state.enabled() {
                        view.focus.focus(window);
                        cx.notify()
                    }
                }),
            )
            .on_click(cx.listener(|view, _, _, cx| {
                let events = view.state.activate(false);
                publish(events, cx)
            }))
            .on_key_down(cx.listener(|view, event: &gpui::KeyDownEvent, _, cx| {
                if space(&event.keystroke.key) {
                    view.state.key_down(true, event.is_held);
                    cx.stop_propagation();
                    cx.notify()
                }
            }))
            .on_key_up(cx.listener(|view, event: &gpui::KeyUpEvent, _, cx| {
                if space(&event.keystroke.key) {
                    let events = view.state.key_up(true);
                    cx.stop_propagation();
                    publish(events, cx)
                }
            }))
    }
}

pub struct ToggleButton {
    state: ToggleButtonState,
    label: SharedString,
    focus: FocusHandle,
    key: Option<SharedString>,
    _blur: Subscription,
}
impl EventEmitter<SelectionEvent> for ToggleButton {}
impl Focusable for ToggleButton {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl ToggleButton {
    pub fn new(
        label: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let blur = cx.on_blur(&focus, window, |view, _, cx| {
            view.key = None;
            cx.notify()
        });
        Self {
            state: ToggleButtonState::default(),
            label: label.into(),
            focus,
            key: None,
            _blur: blur,
        }
    }
    pub fn with_state(mut self, state: ToggleButtonState) -> Self {
        self.state = state;
        self
    }
    pub fn state(&self) -> &ToggleButtonState {
        &self.state
    }
    pub fn set_checked(&mut self, value: CheckedState, cx: &mut Context<Self>) {
        let events = self.state.set_checked(value);
        publish(events, cx)
    }
    pub fn set_enabled(&mut self, value: bool, cx: &mut Context<Self>) {
        self.state.enabled = value;
        if !value {
            self.key = None;
        }
        cx.notify()
    }
    pub fn set_three_state(&mut self, value: bool, cx: &mut Context<Self>) {
        self.state.three_state = value;
        cx.notify()
    }
    pub fn set_command_can_execute(&mut self, value: bool, cx: &mut Context<Self>) {
        self.state.command_can_execute = value;
        if !value {
            self.key = None;
        }
        cx.notify()
    }
    pub fn source_changed(&mut self, value: CheckedState, cx: &mut Context<Self>) {
        let events = self.state.source_changed(value);
        publish(events, cx)
    }
}
impl Render for ToggleButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let checked = self.state.value() == CheckedState::Checked;
        div()
            .id("toggle-button")
            .track_focus(&self.focus)
            .tab_index(0)
            .tab_stop(self.state.is_enabled())
            .min_h(px(32.))
            .px(px(11.))
            .py(px(5.))
            .rounded(px(4.))
            .border_1()
            .border_color(rgba(t.stroke))
            .bg(rgba(if checked { t.accent } else { t.control }))
            .text_color(rgba(if checked { t.on_accent } else { t.text }))
            .when(self.state.value() == CheckedState::Indeterminate, |s| {
                s.bg(rgba(t.pressed))
            })
            .when(!self.state.is_enabled(), |s| s.opacity(0.45))
            .when(self.focus.is_focused(window), |s| {
                s.border_2().border_color(rgba(t.text))
            })
            .child(self.label.clone())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|view, _, window, _| {
                    if view.state.is_enabled() {
                        view.focus.focus(window)
                    }
                }),
            )
            .on_click(cx.listener(|view, _, _, cx| {
                let events = view.state.activate();
                publish(events, cx)
            }))
            .on_key_down(cx.listener(|view, event: &gpui::KeyDownEvent, _, cx| {
                if !view.state.is_enabled() {
                    return;
                }
                let key = &event.keystroke.key;
                if space(key) || key == "enter" {
                    cx.stop_propagation();
                    if !event.is_held && view.key.is_none() {
                        view.key = Some(key.clone().into());
                        cx.notify()
                    }
                } else {
                    view.key = None;
                    cx.notify()
                }
            }))
            .on_key_up(cx.listener(|view, event: &gpui::KeyUpEvent, _, cx| {
                if space(&event.keystroke.key) || event.keystroke.key == "enter" {
                    let pressed = view
                        .key
                        .take()
                        .is_some_and(|key| key.as_ref() == event.keystroke.key);
                    cx.stop_propagation();
                    if pressed {
                        let events = view.state.activate();
                        publish(events, cx)
                    } else {
                        cx.notify()
                    }
                }
            }))
    }
}

pub struct ToggleSwitch {
    state: ToggleSwitchState,
    header: SharedString,
    on_content: SharedString,
    off_content: SharedString,
    focus: FocusHandle,
    _blur: Subscription,
}
impl EventEmitter<SelectionEvent> for ToggleSwitch {}
impl Focusable for ToggleSwitch {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl ToggleSwitch {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        let blur = cx.on_blur(&focus, window, |view, _, cx| {
            view.state.blur();
            cx.notify()
        });
        Self {
            state: ToggleSwitchState::default(),
            header: "".into(),
            on_content: "On".into(),
            off_content: "Off".into(),
            focus,
            _blur: blur,
        }
    }
    pub fn with_state(mut self, state: ToggleSwitchState) -> Self {
        self.state = state;
        self
    }
    pub fn header(mut self, header: impl Into<SharedString>) -> Self {
        self.header = header.into();
        self
    }
    pub fn content(mut self, on: impl Into<SharedString>, off: impl Into<SharedString>) -> Self {
        self.on_content = on.into();
        self.off_content = off.into();
        self
    }
    pub fn state(&self) -> &ToggleSwitchState {
        &self.state
    }
    pub fn set_on(&mut self, value: bool, cx: &mut Context<Self>) {
        let events = self.state.set_on(value, true);
        publish(events, cx)
    }
    pub fn set_enabled(&mut self, value: bool, cx: &mut Context<Self>) {
        self.state.set_enabled(value);
        cx.notify()
    }
    pub fn set_right_to_left(&mut self, value: bool, cx: &mut Context<Self>) {
        self.state.right_to_left = value;
        cx.notify()
    }
    pub fn source_changed(
        &mut self,
        is_on: Option<bool>,
        model_value: Option<bool>,
        cx: &mut Context<Self>,
    ) {
        self.state.source_changed(is_on, model_value);
        cx.notify()
    }
}
impl Render for ToggleSwitch {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let on = self.state.value();
        let enabled = self.state.enabled();
        div()
            .id("switch-root")
            .flex()
            .flex_col()
            .gap(px(4.))
            .min_w(px(154.))
            .text_color(rgba(t.text))
            .when(!self.header.is_empty(), |s| s.child(self.header.clone()))
            .child(
                div()
                    .id("switch-input")
                    .track_focus(&self.focus)
                    .tab_index(0)
                    .tab_stop(enabled)
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .min_h(px(32.))
                    .when(!enabled, |s| s.opacity(0.45))
                    .when(self.focus.is_focused(window), |s| {
                        s.border_2().border_color(rgba(t.text)).rounded(px(2.))
                    })
                    .child(
                        div()
                            .id("track")
                            .relative()
                            .w(px(40.))
                            .h(px(20.))
                            .rounded(px(10.))
                            .border_1()
                            .bg(rgba(if on { t.accent } else { 0 }))
                            .border_color(rgba(if on { t.accent } else { t.secondary }))
                            .child(
                                div()
                                    .absolute()
                                    .left(px(3. + self.state.translation()))
                                    .top(px(3.))
                                    .size(px(12.))
                                    .rounded_full()
                                    .bg(rgba(if on { t.on_accent } else { t.secondary })),
                            )
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|view, event: &gpui::MouseDownEvent, window, cx| {
                                    if view.state.pointer_down(
                                        0,
                                        f32::from(event.position.x),
                                        true,
                                        true,
                                    ) {
                                        view.focus.focus(window);
                                        cx.stop_propagation();
                                        cx.notify()
                                    }
                                }),
                            ),
                    )
                    .child(if on {
                        self.on_content.clone()
                    } else {
                        self.off_content.clone()
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|view, _, window, cx| {
                            view.state.wrap_pointer_down();
                            if view.state.enabled() {
                                view.focus.focus(window)
                            }
                            cx.notify()
                        }),
                    )
                    .on_mouse_move(cx.listener(|view, event: &gpui::MouseMoveEvent, _, cx| {
                        if view.state.dragging() {
                            view.state.pointer_move(0, f32::from(event.position.x));
                            cx.notify()
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|view, event: &gpui::MouseUpEvent, _, cx| {
                            view.state.pointer_move(0, f32::from(event.position.x));
                            let events = view.state.pointer_up(0);
                            publish(events, cx)
                        }),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|view, event: &gpui::MouseUpEvent, _, cx| {
                            view.state.pointer_move(0, f32::from(event.position.x));
                            let events = view.state.pointer_up(0);
                            publish(events, cx)
                        }),
                    )
                    .on_click(cx.listener(|view, _, _, cx| {
                        let events = view.state.click();
                        publish(events, cx)
                    }))
                    .on_key_down(cx.listener(|view, event: &gpui::KeyDownEvent, _, cx| {
                        if let Some(key) = switch_key(&event.keystroke.key) {
                            view.state.key_down(key, event.is_held);
                            cx.stop_propagation();
                            cx.notify()
                        }
                    }))
                    .on_key_up(cx.listener(|view, event: &gpui::KeyUpEvent, _, cx| {
                        if let Some(key) = switch_key(&event.keystroke.key) {
                            let events = view.state.key_up(key);
                            cx.stop_propagation();
                            publish(events, cx)
                        }
                    })),
            )
    }
}
