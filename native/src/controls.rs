//! Native stateful controls. Call crate::init once and use a Root per window.
use crate::Theme;
use gpui::{App, Context, Entity, Window, px, rgba};
pub use gpui_component::{Disableable, Root, Selectable, Sizable, WindowExt};
pub use gpui_component::{
    accordion, alert, avatar, badge, breadcrumb, button, calendar, chart, checkbox, collapsible,
    color_picker, date_picker, dialog, divider, input, label, link, list, menu, notification,
    popover, progress, radio, resizable, scroll, select, setting, sidebar, slider, spinner, switch,
    tab, table, text, tooltip, tree,
};

/// Initializes key bindings, focus navigation, text input, popups and native theme.
pub fn init(cx: &mut App) {
    gpui_component::init(cx);
    Theme::LIGHT.apply(None, cx);
}

impl Theme {
    /// Applies Fluent resources to the shared native component theme.
    /// This setting is application-wide. Use the value-based helpers for local styling.
    pub fn apply(self, window: Option<&mut Window>, cx: &mut App) {
        use gpui_component::{Theme as NativeTheme, ThemeMode};
        NativeTheme::change(
            if self.background == Theme::DARK.background {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            },
            window,
            cx,
        );
        let t = NativeTheme::global_mut(cx);
        t.font_size = px(14.);
        t.radius = px(4.);
        t.radius_lg = px(8.);
        // Root must remain transparent so each view can choose a native backdrop.
        t.background = rgba(0).into();
        t.foreground = rgba(self.text).into();
        t.border = rgba(self.stroke).into();
        t.input = rgba(self.control).into();
        t.secondary = rgba(self.control).into();
        t.secondary_hover = rgba(self.hover).into();
        t.secondary_active = rgba(self.pressed).into();
        t.secondary_foreground = rgba(self.text).into();
        t.muted_foreground = rgba(self.secondary).into();
        t.primary = rgba(self.accent).into();
        t.primary_foreground = rgba(self.on_accent).into();
        t.accent = rgba(self.accent).into();
        t.accent_foreground = rgba(self.on_accent).into();
        t.caret = rgba(self.accent).into();
        t.ring = rgba(self.accent).into();
        t.progress_bar = rgba(self.accent).into();
        t.slider_bar = rgba(self.accent).into();
        t.slider_thumb = rgba(self.accent).into();
        t.link = rgba(self.accent).into();
        t.popover = rgba(self.background).into();
        t.popover_foreground = rgba(self.text).into();
        cx.refresh_windows();
    }
}

/// Persistent text input state, including selection, clipboard and IME composition.
/// Keep the Entity on the parent view instead of recreating it during render.
pub struct TextBox;
impl TextBox {
    pub fn state(window: &mut Window, cx: &mut Context<input::InputState>) -> input::InputState {
        input::InputState::new(window, cx)
    }
    pub fn view(state: &Entity<input::InputState>) -> input::Input {
        input::Input::new(state)
    }
}

pub struct PasswordBox;
impl PasswordBox {
    pub fn state(window: &mut Window, cx: &mut Context<input::InputState>) -> input::InputState {
        input::InputState::new(window, cx).masked(true)
    }
    pub fn view(state: &Entity<input::InputState>) -> input::Input {
        input::Input::new(state).mask_toggle()
    }
}

pub struct RichEditBox;
impl RichEditBox {
    pub fn state(window: &mut Window, cx: &mut Context<input::InputState>) -> input::InputState {
        input::InputState::new(window, cx).multi_line(true)
    }
    pub fn view(state: &Entity<input::InputState>) -> input::Input {
        input::Input::new(state)
    }
}

/// Bundled SVG assets required by native picker and menu affordances.
pub use gpui_component_assets::Assets;
