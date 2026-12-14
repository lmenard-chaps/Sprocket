//! Agent types: who does an agent step (model, tools, MCP servers, when to ask a human, instructions).
//! Shared ones are files in `<data dir>/agents/<id>.yaml`, used by any workflow. A workflow file may also
//! define its own under `agents:`; those win over a shared one of the same name, for that workflow only.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The agent types the tests use, written into a new agents folder in tests only: the app starts with none,
/// and they come from New or Import.
#[cfg(test)]
const EXAMPLES: [(&str, &str); 12] = [
    ("planner.yaml", include_str!("../fixtures/agents/planner.yaml")),
    ("builder.yaml", include_str!("../fixtures/agents/builder.yaml")),
    ("notifier.yaml", include_str!("../fixtures/agents/notifier.yaml")),
    // Development
    ("fixer.yaml", include_str!("../fixtures/agents/fixer.yaml")),
    // Review
    ("code-reviewer.yaml", include_str!("../fixtures/agents/code-reviewer.yaml")),
    ("security-reviewer.yaml", include_str!("../fixtures/agents/security-reviewer.yaml")),
    ("pr-reviewer.yaml", include_str!("../fixtures/agents/pr-reviewer.yaml")),
    ("summarizer.yaml", include_str!("../fixtures/agents/summarizer.yaml")),
    // Design
    ("ui-designer.yaml", include_str!("../fixtures/agents/ui-designer.yaml")),
    ("researcher.yaml", include_str!("../fixtures/agents/researcher.yaml")),
    // Ops: one that only reads (it investigates, and plans a task), one that carries out an approved plan
    ("ops-investigator.yaml", include_str!("../fixtures/agents/ops-investigator.yaml")),
    ("ops-runner.yaml", include_str!("../fixtures/agents/ops-runner.yaml")),
];

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub enum AskPolicy {
    Never,
    BeforeWrites,
    EveryAction,
}

/// An agent type as written in a file (shared, or under a workflow's `agents:`).
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FileAgent {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub model: String,
    pub ask: AskPolicy,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<String>,
    /// MCP servers the agent may use, by their name in Claude Code; none when left out
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mcp: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    /// Whether it may post to its run's board; it can always read it. Yes when left out
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub board: bool,
    /// Whether it may ask other agent types a question (`ask_agent`). Yes when left out
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub colleagues: bool,
    /// Shell commands it runs without asking, whatever its policy: `git diff *` (`*` is any arguments). A command
    /// joined to another, redirected or substituted never matches, and is asked about as usual
    #[serde(default, rename = "allowBash", skip_serializing_if = "Vec::is_empty")]
    pub allow_bash: Vec<String>,
    /// When each of its sessions stops: after so many turns, so much spent, so many minutes of work. Claude Code's
    /// own limits when left out
    #[serde(default, skip_serializing_if = "AgentLimits::is_none")]
    pub limits: AgentLimits,
    /// The Claude Code agent file (`.md`) it was imported from. Its description, tools, instructions and model (when
    /// the file names one) are read from there each time the agent types load; this file keeps the last read
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// An agent type's stop rules, each one optional.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgentLimits {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_turns: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget_usd: Option<f64>,
    /// Minutes of work, waiting for a person aside
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minutes: Option<u32>,
}

impl AgentLimits {
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }

    /// Each one, if set, is more than 0
    pub fn check(&self) -> Result<(), String> {
        if self.max_turns == Some(0) {
            return Err("`limits.maxTurns` is 1 or more".into());
        }
        if self.budget_usd.is_some_and(|b| b.is_nan() || b <= 0.0) {
            return Err("`limits.budgetUsd` is more than 0".into());
        }
        if self.minutes == Some(0) {
            return Err("`limits.minutes` is 1 or more".into());
        }
        Ok(())
    }
}

fn yes() -> bool {
    true
}

fn is_yes(b: &bool) -> bool {
    *b
}

/// An agent type as the rest of the app sees it.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AgentType {
    pub id: String,
    #[serde(default)]
    pub description: Option<String>,
    pub model: String,
    pub ask: AskPolicy,
    pub tools: Vec<String>,
    #[serde(default)]
    pub mcp: Vec<String>,
    pub instructions: Option<String>,
    /// May post to the run's board (it can always read it)
    #[serde(default = "yes")]
    pub board: bool,
    /// May ask other agent types a question
    #[serde(default = "yes")]
    pub colleagues: bool,
    /// Shell commands it runs without asking (`git diff *`)
    #[serde(default)]
    pub allow_bash: Vec<String>,
    /// True for a shared agent type (agents/<id>.yaml), false for one defined in a workflow file
    #[serde(default)]
    pub shared: bool,
    /// When its sessions stop; each left out: Claude Code's own
    #[serde(default)]
    pub limits: AgentLimits,
    /// The Claude Code agent file it follows; null for one made in Sprocket
    #[serde(default)]
    pub source: Option<String>,
    /// Which of Sprocket's own settings its source file names under `sprocket:` (`ask`, `mcp`, `allowBash`, `board`,
    /// `colleagues`): those are the file's, and a change made here would be undone at the next load
    #[serde(default)]
    pub source_owns: Vec<String>,
}

impl AgentType {
    pub fn from_file(id: &str, a: FileAgent, shared: bool) -> Self {
        Self {
            id: id.to_string(),
            description: a.description,
            model: a.model,
            ask: a.ask,
            tools: a.tools,
            mcp: a.mcp,
            instructions: a.instructions,
            board: a.board,
            colleagues: a.colleagues,
            allow_bash: a.allow_bash,
            shared,
            limits: a.limits,
            source: a.source,
            source_owns: Vec::new(),
        }
    }

    pub fn to_file(&self) -> FileAgent {
        FileAgent {
            description: self.description.clone().filter(|d| !d.trim().is_empty()),
            model: self.model.clone(),
            ask: self.ask,
            tools: self.tools.clone(),
            mcp: self.mcp.clone(),
            instructions: self.instructions.clone().filter(|i| !i.trim().is_empty()),
            board: self.board,
            colleagues: self.colleagues,
            allow_bash: self.allow_bash.clone(),
            limits: self.limits,
            source: self.source.clone(),
        }
    }
}

#[derive(Serialize, Debug)]
pub struct Problem {
    pub file: String,
    pub message: String,
}

/// A shared agent type and its file.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SharedAgent {
    #[serde(flatten)]
    pub agent: AgentType,
    pub file: String,
}

#[derive(Serialize, Default, Debug)]
pub struct AgentList {
    pub agents: Vec<SharedAgent>,
    pub problems: Vec<Problem>,
}

impl AgentList {
    pub fn by_id(&self) -> BTreeMap<String, AgentType> {
        self.agents.iter().map(|a| (a.agent.id.clone(), a.agent.clone())).collect()
    }
}

/// `<data dir>/agents`, next to `<data dir>/workflows`.
pub fn dir_next_to(workflows_dir: &Path) -> PathBuf {
    workflows_dir.with_file_name("agents")
}

/// Names of files, steps and agent types: lowercase letters, digits, `-` and `_`, starting with a letter or digit.
pub fn valid_id(id: &str) -> bool {
    let mut chars = id.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        && id.len() <= 64
}

pub fn parse(id: &str, text: &str) -> Result<AgentType, String> {
    let a: FileAgent = serde_yaml::from_str(text).map_err(|e| e.to_string())?;
    if a.model.trim().is_empty() {
        return Err("`model` is empty".into());
    }
    a.limits.check()?;
    Ok(AgentType::from_file(id, a, true))
}

/// Reads every `*.yaml` in `dir`. The folder is made when missing.
pub fn load_all(dir: &Path) -> std::io::Result<AgentList> {
    if !dir.exists() {
        std::fs::create_dir_all(dir)?;
        #[cfg(test)]
        for (name, text) in EXAMPLES {
            std::fs::write(dir.join(name), text)?;
        }
    }
    let mut paths: Vec<_> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "yaml" || x == "yml"))
        .collect();
    paths.sort();

    let mut list = AgentList::default();
    for path in paths {
        let file = path.display().to_string();
        let id = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let parsed = if valid_id(&id) {
            std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|text| parse(&id, &text))
        } else {
            Err("The file name must be lowercase letters, digits, - or _".into())
        };
        match parsed {
            Ok(agent) => {
                let agent = match follow_source(&path, agent) {
                    Ok(agent) => agent,
                    Err((agent, message)) => {
                        list.problems.push(Problem { file: file.clone(), message });
                        agent
                    }
                };
                list.agents.push(SharedAgent { agent, file })
            }
            Err(message) => list.problems.push(Problem { file, message }),
        }
    }
    Ok(list)
}

/// An agent type imported from a Claude Code agent file, brought up to date with it: when the file says something
/// else than the agent type's file, that one is written again. A source that can't be read leaves the agent type as
/// it was last read, with why.
fn follow_source(path: &Path, agent: AgentType) -> Result<AgentType, (AgentType, String)> {
    let Some(source) = agent.source.clone() else { return Ok(agent) };
    let text = match std::fs::read_to_string(&source) {
        Ok(text) => text,
        Err(e) => return Err((agent, format!("Its source {source} can't be read ({e}): as last read"))),
    };
    let md = match ClaudeAgent::read(&text) {
        Ok(md) => md,
        Err(e) => return Err((agent, format!("Its source {source}: {e}. As last read"))),
    };
    let mut file = agent.to_file();
    md.apply_to(&mut file);
    let source_owns = md.sprocket.names();
    if file == agent.to_file() {
        return Ok(AgentType { source_owns, ..agent });
    }
    let written = serde_yaml::to_string(&file).map_err(|e| e.to_string()).and_then(|text| {
        let temp = crate::workflow::temp_beside(path);
        std::fs::write(&temp, &text).and_then(|()| std::fs::rename(&temp, path)).map_err(|e| e.to_string())
    });
    let followed = AgentType { source_owns, ..AgentType::from_file(&agent.id, file, true) };
    match written {
        Ok(()) => Ok(followed),
        Err(e) => Err((followed, format!("Its source {source} changed, and its file can't be written again: {e}"))),
    }
}

/// The model a Claude Code agent's alias stands for; `inherit` or none: the default for a new agent type.
pub fn model_of(alias: Option<&str>) -> String {
    match alias.map(str::trim).unwrap_or("") {
        "" | "inherit" | "sonnet" => "claude-sonnet-5-5".into(),
        "opus" => "claude-opus-5-5".into(),
        "haiku" => "claude-haiku-5-5".into(),
        "fable" => "claude-fable-5-2".into(),
        other => other.into(),
    }
}

/// A name made into an agent type's id: lowercase, anything else than letters, digits, `-` and `_` made `-`.
pub fn id_from(name: &str) -> String {
    let id: String = name.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).collect();
    id.trim_matches(|c| c == '-' || c == '_').to_string()
}

/// The front matter of a Claude Code agent file (`.claude/agents/<name>.md`). Keys Sprocket has no use for
/// (`color`, `mcpServers`, ...) are left out.
#[derive(Deserialize, Default)]
pub struct ClaudeAgentFront {
    pub name: Option<String>,
    pub description: Option<String>,
    model: Option<String>,
    tools: Option<ToolList>,
    /// What only Sprocket has, when the file wants to say it: Claude Code ignores the key
    sprocket: Option<SprocketFront>,
}

/// The `sprocket:` key of an agent file: the settings Claude Code has no word for. Each one it names is the file's
/// from then on, like its tools; each one it leaves out stays as set in Sprocket.
#[derive(Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SprocketFront {
    ask: Option<AskPolicy>,
    mcp: Option<Vec<String>>,
    #[serde(rename = "allowBash")]
    allow_bash: Option<Vec<String>>,
    board: Option<bool>,
    colleagues: Option<bool>,
}

impl SprocketFront {
    /// The settings it names, by their key
    fn names(&self) -> Vec<String> {
        [("ask", self.ask.is_some()), ("mcp", self.mcp.is_some()), ("allowBash", self.allow_bash.is_some()), ("board", self.board.is_some()), ("colleagues", self.colleagues.is_some())]
            .into_iter()
            .filter_map(|(name, named)| named.then(|| name.to_string()))
            .collect()
    }
}

/// A Claude Code file's front matter (between `---` lines, read leniently) and its body.
pub fn front_matter(text: &str) -> Result<(ClaudeAgentFront, String), String> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let rest = text.strip_prefix("---\n").ok_or("No front matter: the file starts with `---`")?;
    let (front, body) = match rest.find("\n---") {
        Some(end) => (&rest[..end], rest[end + 4..].split_once('\n').map_or("", |(_, b)| b)),
        None => return Err("The front matter has no closing `---`".into()),
    };
    let read = match serde_yaml::from_str(front) {
        Ok(read) => read,
        // Read a line at a time, `sprocket:` would be dropped without a word, and an agent that asks before every
        // action would come in asking before writes only
        Err(e) if front.lines().any(|l| l.starts_with("sprocket:")) => return Err(format!("Its `sprocket:` settings can't be read: {e}")),
        Err(_) => loose_front(front),
    };
    Ok((read, body.to_string()))
}

/// `tools: Read, Grep` or a YAML list
#[derive(Deserialize)]
#[serde(untagged)]
enum ToolList {
    Text(String),
    List(Vec<String>),
}

/// Front matter that isn't valid YAML (a description with `: ` in it, unquoted), read a line at a time: `key: value`
/// and `- item` under `tools:`.
fn loose_front(text: &str) -> ClaudeAgentFront {
    let mut front = ClaudeAgentFront::default();
    let mut list: Option<Vec<String>> = None;
    for line in text.lines() {
        if let (Some(items), Some(item)) = (list.as_mut(), line.trim_start().strip_prefix("- ")) {
            items.push(item.trim().to_string());
            continue;
        }
        if let Some(items) = list.take() {
            front.tools = Some(ToolList::List(items));
        }
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = value.trim().trim_matches(|c| c == '"' || c == '\'').to_string();
        match key.trim() {
            "name" => front.name = Some(value),
            "description" => front.description = Some(value),
            "model" => front.model = Some(value),
            "tools" if value.is_empty() => list = Some(Vec::new()),
            "tools" => front.tools = Some(ToolList::Text(value)),
            _ => {}
        }
    }
    if let Some(items) = list {
        front.tools = Some(ToolList::List(items));
    }
    front
}

/// What Sprocket takes from a Claude Code agent file (`.claude/agents/<name>.md`).
pub struct ClaudeAgent {
    pub name: Option<String>,
    description: Option<String>,
    /// None when it names none or says `inherit`
    model: Option<String>,
    /// None: all of them
    tools: Vec<String>,
    instructions: Option<String>,
    sprocket: SprocketFront,
}

impl ClaudeAgent {
    pub fn read(text: &str) -> Result<Self, String> {
        let (front, body) = front_matter(text)?;
        let tools = match front.tools {
            Some(ToolList::Text(t)) => t.split(',').map(|t| t.trim().to_string()).collect(),
            Some(ToolList::List(l)) => l.into_iter().map(|t| t.trim().to_string()).collect(),
            None => Vec::new(),
        };
        let model = front.model.map(|m| m.trim().to_string()).filter(|m| !m.is_empty() && m != "inherit");
        Ok(Self {
            name: front.name.filter(|n| !n.trim().is_empty()),
            description: front.description.map(|d| d.trim().to_string()).filter(|d| !d.is_empty()),
            model: model.map(|m| model_of(Some(&m))),
            tools: tools.into_iter().filter(|t| !t.is_empty() && t != "*").collect(),
            instructions: Some(body.trim().to_string()).filter(|b| !b.is_empty()),
            sprocket: front.sprocket.unwrap_or_default(),
        })
    }

    /// Puts what the file says over an agent type's file: description, tools and instructions, and the model when
    /// it names one. What only Sprocket has (when to ask, MCP servers, limits, ...) stays, except what the file's
    /// `sprocket:` key names.
    pub fn apply_to(&self, file: &mut FileAgent) {
        file.description = self.description.clone();
        file.tools = self.tools.clone();
        file.instructions = self.instructions.clone();
        if let Some(model) = &self.model {
            file.model = model.clone();
        }
        let own = &self.sprocket;
        if let Some(ask) = own.ask {
            file.ask = ask;
        }
        if let Some(mcp) = &own.mcp {
            file.mcp = mcp.clone();
        }
        if let Some(allow) = &own.allow_bash {
            file.allow_bash = allow.clone();
        }
        if let Some(board) = own.board {
            file.board = board;
        }
        if let Some(colleagues) = own.colleagues {
            file.colleagues = colleagues;
        }
    }
}

/// A Claude Code agent file made into a shared agent type that follows it: its name (or `stem`, the file's name) is
/// the id; it asks before writes, as a new agent type does. No `tools`: all of them.
pub fn from_claude_md(stem: &str, text: &str, source: Option<String>) -> Result<(String, FileAgent), String> {
    let md = ClaudeAgent::read(text)?;
    let id = id_from(md.name.as_deref().unwrap_or(stem));
    if !valid_id(&id) {
        return Err(format!("`{id}` can't be an agent type's name: lowercase letters, digits, - or _, at most 64"));
    }
    let mut agent = FileAgent {
        description: None,
        model: model_of(None),
        ask: AskPolicy::BeforeWrites,
        tools: Vec::new(),
        mcp: Vec::new(),
        instructions: None,
        board: true,
        colleagues: true,
        allow_bash: Vec::new(),
        limits: AgentLimits::default(),
        source,
    };
    md.apply_to(&mut agent);
    Ok((id, agent))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_claude_code_agent_files() {
        let (id, a) = from_claude_md("x", "\u{feff}---\r\nname: Code Reviewer\r\ndescription: Reviews code\r\nmodel: opus\r\ntools:\r\n  - Read\r\n  - Grep\r\n---\r\n\r\nYou review.\r\n", None).unwrap();
        assert_eq!((id.as_str(), a.model.as_str(), a.tools.clone()), ("code-reviewer", "claude-opus-5-5", vec!["Read".to_string(), "Grep".into()]));
        assert_eq!((a.description.as_deref(), a.instructions.as_deref(), a.ask), (Some("Reviews code"), Some("You review."), AskPolicy::BeforeWrites));
        // Not valid YAML (`: ` in the description), tools as text, no model, no name: the file's name
        let (id, a) = from_claude_md("my-agent", "---\ndescription: Use it when: always\ntools: Read, Bash\n---\nBody", None).unwrap();
        assert_eq!((id.as_str(), a.model.as_str(), a.tools.len()), ("my-agent", "claude-sonnet-5-5", 2));
        assert_eq!(a.description.as_deref(), Some("Use it when: always"));
        assert!(serde_yaml::from_str::<FileAgent>(&serde_yaml::to_string(&a).unwrap()).is_ok());
        assert!(from_claude_md("x", "No front matter", None).is_err());
        assert!(from_claude_md("x", "---\nname: x\n", None).is_err());
    }

    #[test]
    fn an_agent_file_can_carry_sprockets_own_settings() {
        let md = "---\nname: ops-runner\ntools: Read, Bash\nsprocket:\n  ask: every-action\n  mcp: [scloud-metaapi]\n  allowBash:\n  - git diff *\n  board: false\n---\nRun.";
        let (_, mut a) = from_claude_md("x", md, None).unwrap();
        assert_eq!((a.ask, a.mcp.clone(), a.allow_bash.clone(), a.board, a.colleagues), (AskPolicy::EveryAction, vec!["scloud-metaapi".to_string()], vec!["git diff *".to_string()], false, true));
        // What it names is the file's; what it leaves out stays as set in Sprocket
        a.colleagues = false;
        a.ask = AskPolicy::Never;
        ClaudeAgent::read(md).unwrap().apply_to(&mut a);
        assert_eq!((a.ask, a.colleagues), (AskPolicy::EveryAction, false));
        assert_eq!(ClaudeAgent::read(md).unwrap().sprocket.names(), ["ask", "mcp", "allowBash", "board"]);
        // Settings that can't be read are an error, never dropped: neither a wrong key nor front matter that isn't YAML
        assert!(from_claude_md("x", "---\nname: x\nsprocket:\n  asks: never\n---\n", None).unwrap_err().contains("`sprocket:` settings"));
        assert!(from_claude_md("x", "---\ndescription: Use it when: always\nsprocket:\n  ask: never\n---\n", None).unwrap_err().contains("`sprocket:` settings"));
    }

    #[test]
    fn the_examples_parse_and_ids_are_checked() {
        for (name, text) in EXAMPLES {
            parse(name.trim_end_matches(".yaml"), text).unwrap();
        }
        assert!(valid_id("planner") && valid_id("code-review_2"));
        assert!(!valid_id("Planner") && !valid_id("-x") && !valid_id("a b") && !valid_id(""));
        assert!(parse("x", "model: m\nask: sometimes").is_err());
        assert!(parse("x", "model: ''\nask: never").unwrap_err().contains("empty"));
    }

    #[test]
    fn writes_back_what_it_read() {
        let a = parse("planner", EXAMPLES[0].1).unwrap();
        let again = serde_yaml::to_string(&a.to_file()).unwrap();
        assert_eq!(parse("planner", &again).unwrap().to_file(), a.to_file());
    }
}
