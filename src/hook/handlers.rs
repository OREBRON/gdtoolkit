//! Our entries among the hooks of a settings file: event -> groups -> handlers.

use serde_json::{Map, Value, json};

const COMMAND: &str = "gdtoolkit hook run";

const EVENTS: [&str; 2] = ["SessionStart", "Stop"];

/// Seconds that the agent waits for the hook
const TIMEOUT: u32 = 60;

type Object = Map<String, Value>;

/// Whether any event has our hook
pub fn is_in(settings: &Object) -> bool {
    let hooks = settings.get("hooks").and_then(Value::as_object);
    hooks.is_some_and(|hooks| hooks.values().any(has_ours))
}

/// Adds our hook to the events that lack it. Returns whether there were any.
pub fn add(settings: &mut Object) -> bool {
    let hooks = settings.entry("hooks").or_insert_with(|| json!({}));
    let Some(hooks) = hooks.as_object_mut() else {
        return false;
    };
    EVENTS.map(|event| add_to(hooks, event)).contains(&true)
}

fn add_to(hooks: &mut Object, event: &str) -> bool {
    let groups = hooks.entry(event).or_insert_with(|| json!([]));
    if has_ours(groups) {
        return false;
    }
    let handler = json!({ "type": "command", "command": COMMAND, "timeout": TIMEOUT });
    let group = json!({ "hooks": [handler] });
    let groups = groups.as_array_mut();
    groups.map(|groups| groups.push(group)).is_some()
}

/// Removes our hook and everything that is empty without it. Returns whether it was there.
pub fn remove(settings: &mut Object) -> bool {
    if !is_in(settings) {
        return false;
    }
    let hooks = settings.get_mut("hooks").and_then(Value::as_object_mut);
    if let Some(hooks) = hooks {
        hooks.retain(|_, event| !is_emptied(Some(event), without_ours));
        if hooks.is_empty() {
            // `remove` would change the order of the other keys.
            settings.shift_remove("hooks");
        }
    }
    true
}

/// Whether something is left of a group without our handlers
fn without_ours(group: &mut Value) -> bool {
    !is_emptied(group.get_mut("hooks"), |handler| !is_ours(handler))
}

/// Keeps only some items of a list. Returns whether that emptied it; it may have been empty before.
fn is_emptied(list: Option<&mut Value>, is_kept: impl FnMut(&mut Value) -> bool) -> bool {
    let list = list.and_then(Value::as_array_mut);
    list.is_some_and(|list| {
        let was_empty = list.is_empty();
        list.retain_mut(is_kept);
        list.is_empty() && !was_empty
    })
}

fn has_ours(event: &Value) -> bool {
    let groups = event.as_array().into_iter().flatten();
    groups
        .filter_map(|group| group.get("hooks")?.as_array())
        .flatten()
        .any(is_ours)
}

fn is_ours(handler: &Value) -> bool {
    handler
        .get("command")
        .is_some_and(|command| command == COMMAND)
}
