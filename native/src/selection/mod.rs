//! Selection behavior ported from the Vue source at 5ee6148.
//! Platform input and rendering are kept separate from the source state machines.
mod check_box;
mod toggle_button;
mod toggle_switch;
mod view;
pub use check_box::CheckBoxState;
pub use toggle_button::ToggleButtonState;
pub use toggle_switch::{SwitchKey, ToggleSwitchState};
pub use view::{CheckBox, ToggleButton, ToggleSwitch};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckedState {
    #[default]
    Unchecked,
    Checked,
    Indeterminate,
}
impl CheckedState {
    pub fn from_bool(value: bool) -> Self {
        if value {
            Self::Checked
        } else {
            Self::Unchecked
        }
    }
    pub fn as_option(self) -> Option<bool> {
        match self {
            Self::Checked => Some(true),
            Self::Unchecked => Some(false),
            Self::Indeterminate => None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectionEvent {
    UpdateIsChecked(CheckedState),
    WriteIsCheckedBinding(CheckedState),
    Checked,
    Unchecked,
    Indeterminate,
    Click,
    UpdateIsOn(bool),
    WriteIsOnBinding(bool),
    UpdateModelValue(bool),
    Toggled(bool),
}
pub(crate) fn changed(value: CheckedState) -> SelectionEvent {
    match value {
        CheckedState::Checked => SelectionEvent::Checked,
        CheckedState::Unchecked => SelectionEvent::Unchecked,
        CheckedState::Indeterminate => SelectionEvent::Indeterminate,
    }
}

#[cfg(test)]
mod tests;
