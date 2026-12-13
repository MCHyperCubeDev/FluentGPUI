//! Controlled rating, paging, time and expansion elements.
use crate::controls::button::{Button, ButtonVariants};
use crate::navigation::Pager;
use crate::{Orientation, Theme, stack_panel};
use gpui::{App, Div, ElementId, SharedString, Window, div, prelude::*, px};
use std::rc::Rc;

type Change<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

pub fn rating(
    scope: impl Into<SharedString>,
    value: usize,
    maximum: usize,
    on_change: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let scope = scope.into();
    let on_change: Change<usize> = Rc::new(on_change);
    stack_panel(Orientation::Horizontal, 4.).children((1..=maximum).map(|i| {
        let on_change = on_change.clone();
        Button::new(ElementId::Name(format!("{scope}/{i}").into()))
            .ghost()
            .label(if i <= value { "★" } else { "☆" })
            .on_click(move |_, window, cx| on_change(if i == value { 0 } else { i }, window, cx))
    }))
}

pub fn pager(
    scope: impl Into<SharedString>,
    state: Pager,
    on_change: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let scope = scope.into();
    let on_change: Change<usize> = Rc::new(on_change);
    // Render a bounded neighborhood even for very large datasets.
    let current = state.index().unwrap_or(0);
    let start = current.saturating_sub(2);
    let end = current.saturating_add(3).min(state.count());
    let mut panel = stack_panel(Orientation::Horizontal, 4.);
    for (suffix, label, target, disabled) in [
        (
            "previous",
            "‹",
            current.saturating_sub(1),
            state.index().is_none() || current == 0,
        ),
        (
            "next",
            "›",
            current.saturating_add(1),
            state.index().is_none() || current + 1 >= state.count(),
        ),
    ] {
        let cb = on_change.clone();
        use crate::controls::Disableable;
        let button = Button::new(SharedString::from(format!("{scope}/{suffix}")))
            .label(label)
            .disabled(disabled)
            .on_click(move |_, w, cx| cb(target, w, cx));
        if suffix == "previous" {
            panel = panel.child(button);
        } else {
            for i in start..end {
                let cb = on_change.clone();
                let button = Button::new(SharedString::from(format!("{scope}/{i}")))
                    .label((i + 1).to_string());
                panel = panel.child(
                    if Some(i) == state.index() {
                        button.primary()
                    } else {
                        button.ghost()
                    }
                    .on_click(move |_, w, cx| cb(i, w, cx)),
                );
            }
            panel = panel.child(button);
        }
    }
    panel
}

/// Validated 24-hour clock value. Avoids invalid hours and minutes in callbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    hour: u8,
    minute: u8,
}
impl Time {
    pub fn new(hour: u8, minute: u8) -> Option<Self> {
        (hour < 24 && minute < 60).then_some(Self { hour, minute })
    }
    pub fn hour(self) -> u8 {
        self.hour
    }
    pub fn minute(self) -> u8 {
        self.minute
    }
    pub fn step(self, minutes: i32) -> Self {
        let value = (i64::from(self.hour) * 60 + i64::from(self.minute) + i64::from(minutes))
            .rem_euclid(1440);
        Self {
            hour: (value / 60) as u8,
            minute: (value % 60) as u8,
        }
    }
}

pub fn time_picker(
    scope: impl Into<SharedString>,
    time: Time,
    on_change: impl Fn(Time, &mut Window, &mut App) + 'static,
) -> Div {
    let scope = scope.into();
    let cb: Change<Time> = Rc::new(on_change);
    let mut panel = stack_panel(Orientation::Horizontal, 8.).items_center();
    for (name, label, minutes) in [("hour-down", "−1h", -60), ("minute-down", "−1m", -1)] {
        let cb = cb.clone();
        panel = panel.child(
            Button::new(SharedString::from(format!("{scope}/{name}")))
                .label(label)
                .on_click(move |_, w, cx| cb(time.step(minutes), w, cx)),
        );
    }
    panel = panel.child(format!("{:02}:{:02}", time.hour, time.minute));
    for (name, label, minutes) in [("minute-up", "+1m", 1), ("hour-up", "+1h", 60)] {
        let cb = cb.clone();
        panel = panel.child(
            Button::new(SharedString::from(format!("{scope}/{name}")))
                .label(label)
                .on_click(move |_, w, cx| cb(time.step(minutes), w, cx)),
        );
    }
    panel
}

pub fn expander(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    expanded: bool,
    theme: Theme,
    content: impl IntoElement,
    on_toggle: impl Fn(bool, &mut Window, &mut App) + 'static,
) -> Div {
    theme.border().p(px(12.)).child(
        stack_panel(Orientation::Vertical, 8.)
            .child(
                Button::new(id)
                    .label(format!(
                        "{} {}",
                        if expanded { "▾" } else { "▸" },
                        title.into()
                    ))
                    .on_click(move |_, w, cx| on_toggle(!expanded, w, cx)),
            )
            .when(expanded, |s| s.child(content)),
    )
}

pub fn info_badge(value: usize, theme: Theme) -> Div {
    div()
        .min_w(px(16.))
        .h(px(16.))
        .px(px(4.))
        .rounded_full()
        .bg(gpui::rgba(theme.accent))
        .text_color(gpui::rgba(theme.on_accent))
        .text_size(px(12.))
        .child(if value > 99 {
            "99+".into()
        } else {
            value.to_string()
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn time_wraps_at_midnight_and_validates() {
        assert!(Time::new(24, 0).is_none());
        assert!(Time::new(0, 60).is_none());
        assert_eq!(Time::new(23, 59).unwrap().step(1), Time::new(0, 0).unwrap());
        assert_eq!(
            Time::new(0, 0).unwrap().step(-1),
            Time::new(23, 59).unwrap()
        );
        assert_eq!(
            Time::new(12, 0).unwrap().step(1440),
            Time::new(12, 0).unwrap()
        );
    }
}
