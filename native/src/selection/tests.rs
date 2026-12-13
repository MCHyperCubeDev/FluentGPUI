//! Expectations are produced by executing original Vue handlers, not by a
//! second implementation of these Rust state machines.
use super::*;
use serde_json::{Value, json};
fn checked(v: &Value) -> CheckedState {
    match v.as_bool() {
        Some(true) => CheckedState::Checked,
        Some(false) => CheckedState::Unchecked,
        None => CheckedState::Indeterminate,
    }
}
fn source(v: Option<&Value>) -> Option<CheckedState> {
    v.map(checked)
}
fn events(events: Vec<SelectionEvent>) -> Value {
    Value::Array(
        events
            .into_iter()
            .map(|event| match event {
                SelectionEvent::UpdateIsChecked(v) => {
                    json!({"name":"update:IsChecked","value":v.as_option()})
                }
                SelectionEvent::WriteIsCheckedBinding(v) => {
                    json!({"name":"binding","value":v.as_option()})
                }
                SelectionEvent::Checked => json!({"name":"Checked"}),
                SelectionEvent::Unchecked => json!({"name":"Unchecked"}),
                SelectionEvent::Indeterminate => json!({"name":"Indeterminate"}),
                SelectionEvent::Click => json!({"name":"Click"}),
                SelectionEvent::UpdateIsOn(v) => json!({"name":"update:IsOn","value":v}),
                SelectionEvent::WriteIsOnBinding(v) => json!({"name":"binding","value":v}),
                SelectionEvent::UpdateModelValue(v) => {
                    json!({"name":"update:modelValue","value":v})
                }
                SelectionEvent::Toggled(v) => json!({"name":"Toggled","value":v}),
            })
            .collect(),
    )
}
fn key(action: &Value) -> SwitchKey {
    match action["key"].as_str().unwrap_or(" ") {
        " " => SwitchKey::Space,
        "ArrowLeft" => SwitchKey::Left,
        "ArrowRight" => SwitchKey::Right,
        "ArrowUp" => SwitchKey::Up,
        "ArrowDown" => SwitchKey::Down,
        "Home" => SwitchKey::Home,
        "End" => SwitchKey::End,
        key => panic!("Unsupported switch key {key}"),
    }
}
#[test]
fn state_and_event_order_match_original_vue_traces() {
    let fixtures: Value =
        serde_json::from_str(include_str!("../../specs/selection-traces.json")).unwrap();
    let mut operations = 0;
    for trace in fixtures["traces"].as_array().unwrap() {
        let initial = &trace["initial"];
        let mut checkbox = CheckBoxState::new(
            source(initial.get("value")),
            initial["three"].as_bool().unwrap_or(false),
        );
        let mut toggle = ToggleButtonState::new(
            initial.get("value").map(checked).unwrap_or_default(),
            initial["three"].as_bool().unwrap_or(false),
        );
        let mut switch = ToggleSwitchState::new(
            initial.get("value").and_then(Value::as_bool),
            initial.get("model").and_then(Value::as_bool),
        );
        for (index, step) in trace["steps"].as_array().unwrap().iter().enumerate() {
            operations += 1;
            let a = &step["action"];
            let kind = a["kind"].as_str().unwrap();
            let value = &a["value"];
            let repeat = a["repeat"].as_bool().unwrap_or(false);
            let component = trace["component"].as_str().unwrap();
            let result = match component {
                "CheckBox" => match kind {
                    "activate" => checkbox.activate(repeat),
                    "set" => checkbox.set_checked(checked(value)),
                    "source" => {
                        checkbox.source_changed(if a["unbound"] == true {
                            None
                        } else {
                            source(a.get("value"))
                        });
                        vec![]
                    }
                    "enabled" => {
                        checkbox.set_enabled(value.as_bool().unwrap());
                        vec![]
                    }
                    "three" => {
                        checkbox.three_state = value.as_bool().unwrap();
                        vec![]
                    }
                    "keydown" => {
                        checkbox.key_down(a["key"].as_str().unwrap_or(" ") == " ", repeat);
                        vec![]
                    }
                    "keyup" => checkbox.key_up(a["key"].as_str().unwrap_or(" ") == " "),
                    "blur" => {
                        checkbox.blur();
                        vec![]
                    }
                    _ => panic!("Unhandled {kind}"),
                },
                "ToggleButton" => match kind {
                    "activate" => toggle.activate(),
                    "set" => toggle.set_checked(checked(value)),
                    "source" => toggle.source_changed(checked(value)),
                    "enabled" => {
                        toggle.enabled = value.as_bool().unwrap();
                        vec![]
                    }
                    _ => panic!("Unhandled {kind}"),
                },
                "ToggleSwitch" => {
                    let pointer = a["pointer"].as_u64().unwrap_or(1);
                    let x = a["x"].as_f64().unwrap_or(0.) as f32;
                    match kind {
                        "activate" => switch.click(),
                        "set" => switch.set_on(value.as_bool().unwrap(), true),
                        "source" => {
                            switch.source_changed(
                                a.get("value").and_then(Value::as_bool),
                                a.get("model").and_then(Value::as_bool),
                            );
                            vec![]
                        }
                        "enabled" => {
                            switch.set_enabled(value.as_bool().unwrap());
                            vec![]
                        }
                        "rtl" => {
                            switch.right_to_left = value.as_bool().unwrap();
                            vec![]
                        }
                        "wrapdown" => {
                            switch.wrap_pointer_down();
                            vec![]
                        }
                        "down" => {
                            switch.pointer_down(
                                pointer,
                                x,
                                a["primary"] != false,
                                a["button"].as_i64().unwrap_or(0) == 0,
                            );
                            vec![]
                        }
                        "move" => {
                            switch.pointer_move(pointer, x);
                            vec![]
                        }
                        "up" => switch.pointer_up(pointer),
                        "cancel" | "capturelost" => {
                            switch.pointer_cancel(pointer);
                            vec![]
                        }
                        "keydown" => {
                            switch.key_down(key(a), repeat);
                            vec![]
                        }
                        "keyup" => switch.key_up(key(a)),
                        "blur" => {
                            switch.blur();
                            vec![]
                        }
                        _ => panic!("Unhandled {kind}"),
                    }
                }
                _ => panic!("Unhandled component {component}"),
            };
            let state = match component {
                "CheckBox" => json!(checkbox.value().as_option()),
                "ToggleButton" => json!(toggle.value().as_option()),
                _ => json!(switch.value()),
            };
            let context = format!("{} / step {} / {}", trace["name"], index, kind);
            assert_eq!(state, step["state"], "state {context}");
            assert_eq!(events(result), step["events"], "event order {context}");
        }
    }
    assert!(operations >= 100);
}
