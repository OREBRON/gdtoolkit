//! The agents that can run the hook, and where each of them looks for it.

use clap::Args;

pub struct Agent {
    pub name: &'static str,
    /// Relative to the project folder
    pub file: &'static str,
}

pub const CLAUDE: Agent = Agent {
    name: "Claude Code",
    file: ".claude/settings.json",
};

pub const CODEX: Agent = Agent {
    name: "Codex",
    file: ".codex/hooks.json",
};

/// Without a flag, both are meant.
#[derive(Args)]
pub struct Chosen {
    /// Only for Claude Code (.claude/settings.json)
    #[arg(long)]
    claude: bool,

    /// Only for Codex (.codex/hooks.json)
    #[arg(long)]
    codex: bool,
}

impl Chosen {
    pub fn agents(&self) -> Vec<Agent> {
        let claude = (self.claude || !self.codex).then_some(CLAUDE);
        let codex = self.has_codex().then_some(CODEX);
        claude.into_iter().chain(codex).collect()
    }

    pub fn has_codex(&self) -> bool {
        self.codex || !self.claude
    }
}
