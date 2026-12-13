// Source src/components/ToggleButton.vue at 5ee6148.
// The source watcher and null-to-false activation differ from CheckBox.
use super::{CheckedState as State, SelectionEvent as Event, changed};
#[derive(Clone, Debug)]
pub struct ToggleButtonState {
    source: State,
    local: Option<State>,
    pub three_state: bool,
    pub enabled: bool,
    pub command_can_execute: bool,
}
impl Default for ToggleButtonState {
    fn default() -> Self {
        Self::new(State::Unchecked, false)
    }
}
impl ToggleButtonState {
    pub fn new(source: State, three_state: bool) -> Self {
        Self {
            source,
            local: None,
            three_state,
            enabled: true,
            command_can_execute: true,
        }
    }
    pub fn value(&self) -> State {
        self.local.unwrap_or(self.source)
    }
    pub fn is_enabled(&self) -> bool {
        self.enabled && self.command_can_execute
    }
    pub fn set_checked(&mut self, value: State) -> Vec<Event> {
        if value == self.value() {
            return vec![];
        }
        self.local = Some(value);
        vec![Event::WriteIsCheckedBinding(value), changed(value)]
    }
    pub fn activate(&mut self) -> Vec<Event> {
        if !self.is_enabled() {
            return vec![];
        }
        let next = match self.value() {
            State::Checked => {
                if self.three_state {
                    State::Indeterminate
                } else {
                    State::Unchecked
                }
            }
            State::Unchecked => State::Checked,
            State::Indeterminate => State::Unchecked,
        };
        let mut events = self.set_checked(next);
        events.push(Event::Click);
        events
    }
    pub fn source_changed(&mut self, value: State) -> Vec<Event> {
        if self.source == value {
            return vec![];
        }
        let already_raised = self.local == Some(value);
        self.local = None;
        self.source = value;
        if already_raised {
            vec![]
        } else {
            vec![changed(value)]
        }
    }
}
