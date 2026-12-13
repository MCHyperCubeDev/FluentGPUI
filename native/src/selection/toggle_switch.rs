// Source src/components/ToggleSwitch.vue at 5ee6148.
// Maps setIsOn, binding source updates, pointer capture and keyboard handlers.
use super::SelectionEvent as Event;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchKey {
    Space,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
}
#[derive(Clone, Copy, Debug)]
struct Drag {
    pointer: u64,
    start: f32,
    initial: bool,
    moved: bool,
    translation: f32,
}
#[derive(Clone, Debug)]
pub struct ToggleSwitchState {
    on: bool,
    source: Option<bool>,
    model_source: Option<bool>,
    enabled: bool,
    pub right_to_left: bool,
    key: Option<SwitchKey>,
    drag: Option<Drag>,
    suppress_click: bool,
}
impl Default for ToggleSwitchState {
    fn default() -> Self {
        Self::new(None, None)
    }
}
impl ToggleSwitchState {
    pub fn new(source: Option<bool>, model_source: Option<bool>) -> Self {
        Self {
            on: source.or(model_source).unwrap_or(false),
            source,
            model_source,
            enabled: true,
            right_to_left: false,
            key: None,
            drag: None,
            suppress_click: false,
        }
    }
    pub fn value(&self) -> bool {
        self.on
    }
    pub fn enabled(&self) -> bool {
        self.enabled
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub fn translation(&self) -> f32 {
        self.drag
            .map(|d| d.translation)
            .unwrap_or(if self.on { 20. } else { 0. })
    }
    pub fn set_enabled(&mut self, value: bool) {
        if self.enabled == value {
            return;
        }
        self.enabled = value;
        if !value {
            self.key = None;
            self.drag = None;
            self.suppress_click = true;
        }
    }
    pub fn source_changed(&mut self, source: Option<bool>, model: Option<bool>) {
        if self.source == source && self.model_source == model {
            return;
        }
        self.source = source;
        self.model_source = model;
        self.on = source.or(model).unwrap_or(self.on);
    }
    pub fn set_on(&mut self, value: bool, programmatic: bool) -> Vec<Event> {
        if (!programmatic && !self.enabled) || value == self.on {
            return vec![];
        }
        self.on = value;
        vec![
            Event::UpdateIsOn(value),
            Event::WriteIsOnBinding(value),
            Event::UpdateModelValue(value),
            Event::Toggled(value),
        ]
    }
    pub fn wrap_pointer_down(&mut self) {
        self.suppress_click = false;
    }
    pub fn click(&mut self) -> Vec<Event> {
        if !self.enabled {
            return vec![];
        }
        if self.suppress_click {
            self.suppress_click = false;
            return vec![];
        }
        self.set_on(!self.on, false)
    }
    pub fn pointer_down(&mut self, pointer: u64, x: f32, primary: bool, left_button: bool) -> bool {
        if !self.enabled || self.drag.is_some() || !primary || !left_button || !x.is_finite() {
            return false;
        }
        self.key = None;
        self.suppress_click = false;
        self.drag = Some(Drag {
            pointer,
            start: x,
            initial: self.on,
            moved: false,
            translation: if self.on { 20. } else { 0. },
        });
        true
    }
    pub fn pointer_move(&mut self, pointer: u64, x: f32) {
        if !x.is_finite() {
            return;
        }
        if let Some(d) = &mut self.drag {
            if d.pointer != pointer {
                return;
            }
            let delta = x - d.start;
            if delta.abs() > 3. {
                d.moved = true;
            }
            d.translation = ((if d.initial { 20. } else { 0. }) + delta).clamp(0., 20.);
        }
    }
    pub fn pointer_up(&mut self, pointer: u64) -> Vec<Event> {
        let Some(d) = self.drag.filter(|d| d.pointer == pointer) else {
            return vec![];
        };
        self.drag = None;
        self.suppress_click = true;
        let toggle = if d.moved {
            if d.initial {
                d.translation <= 10.
            } else {
                d.translation >= 10.
            }
        } else {
            true
        };
        self.set_on(if toggle { !d.initial } else { d.initial }, false)
    }
    pub fn pointer_cancel(&mut self, pointer: u64) {
        if self.drag.is_some_and(|d| d.pointer == pointer) {
            self.drag = None;
            self.suppress_click = true;
        }
    }
    pub fn key_down(&mut self, key: SwitchKey, repeat: bool) {
        if !self.enabled || repeat || self.key.is_some() || self.drag.is_some() {
            return;
        }
        self.key = Some(key);
        self.suppress_click = false;
    }
    pub fn key_up(&mut self, key: SwitchKey) -> Vec<Event> {
        let accepted = self.key == Some(key);
        self.key = None;
        if !accepted || !self.enabled || self.drag.is_some() {
            return vec![];
        }
        let value = match key {
            SwitchKey::Space => !self.on,
            SwitchKey::Up | SwitchKey::End => true,
            SwitchKey::Left => self.right_to_left,
            SwitchKey::Right => !self.right_to_left,
            SwitchKey::Down | SwitchKey::Home => false,
        };
        self.set_on(value, false)
    }
    pub fn blur(&mut self) {
        self.key = None;
    }
}
