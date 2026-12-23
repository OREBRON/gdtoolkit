//! Settings files of the agents, before and after `hook install`.

use serde_json::{Value, json};

/// Settings that have nothing to do with the tool. The keys are not in alphabetical order.
const OTHERS: &str = r#"{
	"permissions": {
		"allow": [
			"Bash(ls)"
		]
	},
	"hooks": {
		"Stop": [
			{
				"hooks": [
					{
						"type": "command",
						"command": "echo done"
					}
				]
			}
		],
		"PreToolUse": []
	},
	"env": {
		"B": "1",
		"A": "ü"
	}
}"#;

/// The same settings with every indentation, with and without a final newline
pub fn styles() -> Vec<(&'static str, String)> {
    let mut styles = Vec::new();
    for indentation in ["\t", "  ", "    "] {
        let text = OTHERS.replace('\t', indentation);
        styles.push((indentation, text.clone() + "\n"));
        styles.push((indentation, text));
    }
    styles
}

/// Settings of somebody else
pub fn others() -> String {
    OTHERS.replace('\t', "  ") + "\n"
}

pub fn handler(command: &str) -> Value {
    json!({"type": "command", "command": command, "timeout": 60})
}

pub fn ours() -> Value {
    handler("gdtoolkit hook run")
}

/// A group with the hook of the tool
pub fn group() -> Value {
    json!({"hooks": [ours()]})
}
