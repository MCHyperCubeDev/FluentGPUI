// Source src/components/CheckBox.vue at 5ee6148.
// Maps currentValue, emitState, toggle, keyboard handlers and source watcher.
use super::{CheckedState as State, SelectionEvent as Event, changed};
#[derive(Clone, Debug)]
pub struct CheckBoxState {
    source: Option<State>,
    bound: Option<State>,
    local_checked: bool,
    pub three_state: bool,
    pub tab_stop: bool,
    enabled: bool,
    space_pressed: bool,
}
impl Default for CheckBoxState {
    fn default() -> Self {
        Self::new(None, false)
    }
}
impl CheckBoxState {
    pub fn new(source: Option<State>, three_state: bool) -> Self {
        Self {
            source,
            bound: source,
            local_checked: false,
            three_state,
            tab_stop: true,
            enabled: true,
            space_pressed: false,
        }
    }
    pub fn value(&self) -> State {
        self.bound.unwrap_or(State::from_bool(self.local_checked))
    }
    pub fn is_indeterminate(&self) -> bool {
        self.three_state && self.value() == State::Indeterminate
    }
    pub fn enabled(&self) -> bool {
        self.enabled
    }
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.space_pressed = false;
        }
    }
    /// Source updates are silent. Sending the same source value again keeps a
    /// local OneWay target override, matching Vue's primitive-value watcher.
    pub fn source_changed(&mut self, value: Option<State>) {
        if self.source != value {
            self.source = value;
            self.bound = value;
        }
    }
    /// The public IsChecked setter remains writable while user input is disabled.
    pub fn set_checked(&mut self, value: State) -> Vec<Event> {
        if value == self.value() {
            return vec![];
        }
        self.bound = Some(value);
        self.local_checked = value == State::Checked;
        vec![
            Event::UpdateIsChecked(value),
            Event::WriteIsCheckedBinding(value),
            changed(value),
        ]
    }
    pub fn activate(&mut self, keyboard_repeat: bool) -> Vec<Event> {
        if !self.enabled || keyboard_repeat {
            return vec![];
        }
        let next = if self.three_state {
            match self.value() {
                State::Unchecked => State::Checked,
                State::Checked => State::Indeterminate,
                State::Indeterminate => State::Unchecked,
            }
        } else {
            State::from_bool(self.value() != State::Checked)
        };
        let mut events = self.set_checked(next);
        events.push(Event::Click);
        events
    }
    pub fn key_down(&mut self, space: bool, repeat: bool) {
        if space && !repeat && self.enabled {
            self.space_pressed = true;
        }
    }
    pub fn key_up(&mut self, space: bool) -> Vec<Event> {
        if !space {
            return vec![];
        }
        let invoke = self.space_pressed && self.enabled;
        self.space_pressed = false;
        if invoke { self.activate(false) } else { vec![] }
    }
    pub fn blur(&mut self) {
        self.space_pressed = false;
    }
}
