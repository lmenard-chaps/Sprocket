//! Skills and commands an agent step can be given: Claude Code skill folders (a `SKILL.md` and whatever it refers
//! to) and command files (`<name>.md`, as in `.claude/commands`). Sprocket keeps a pointer to each,
//! `<data dir>/skills/<id>.yaml` or `<data dir>/commands/<id>.yaml` with `source:` its folder or file, and reads the
//! source itself every time: what it says now is what a step gets. The agent host copies the ones a step lists into a
//! plugin of its own for that session (see agent-host/src/skills.ts), where the agent calls them with the Skill tool.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::agent::{self, Problem};

/// What a library holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// A folder with a SKILL.md
    Skill,
    /// A command's `.md` file
    Command,
}

impl Kind {
    fn noun(self) -> &'static str {
        match self {
            Kind::Skill => "skill",
            Kind::Command => "command",
        }
    }

    /// `<data dir>/skills` or `<data dir>/commands`, next to `<data dir>/workflows`.
    pub fn dir_next_to(self, workflows_dir: &Path) -> PathBuf {
        workflows_dir.with_file_name(match self {
            Kind::Skill => "skills",
            Kind::Command => "commands",
        })
    }

    /// The file whose front matter says what it is
    fn md(self, source: &Path) -> PathBuf {
        match self {
            Kind::Skill => source.join("SKILL.md"),
            Kind::Command => source.to_path_buf(),
        }
    }
}

/// The file Sprocket keeps for a skill or a command.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct FileEntry {
    /// The skill's folder, or the command's file
    source: String,
}

/// A skill or a command as the app shows it: read from its source.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// The name steps give it by: its file's name
    pub id: String,
    pub description: Option<String>,
    /// Its folder (a skill) or file (a command)
    pub source: String,
    /// Sprocket's file for it
    pub file: String,
}

#[derive(Serialize, Default, Debug)]
pub struct Library {
    pub items: Vec<Entry>,
    pub problems: Vec<Problem>,
}

impl Library {
    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.items.iter().find(|s| s.id == id)
    }
}

/// What a source's front matter says: its `name` and `description`. A command needs none; a skill does.
fn read_md(kind: Kind, source: &Path) -> Result<(Option<String>, Option<String>), String> {
    let md = kind.md(source);
    let text = std::fs::read_to_string(&md).map_err(|e| format!("{} can't be read: {e}", md.display()))?;
    let front = match agent::front_matter(&text) {
        Ok((front, _)) => front,
        Err(_) if kind == Kind::Command => return Ok((None, None)),
        Err(e) => return Err(format!("{}: {e}", md.display())),
    };
    Ok((front.name.filter(|n| !n.trim().is_empty()), front.description.map(|d| d.trim().to_string()).filter(|d| !d.is_empty())))
}

/// Every skill or command in `dir`; the folder is made when missing. One whose source is gone or can't be read is
/// a problem, not an entry.
pub fn load_all(kind: Kind, dir: &Path) -> std::io::Result<Library> {
    std::fs::create_dir_all(dir)?;
    let mut paths: Vec<_> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "yaml" || x == "yml"))
        .collect();
    paths.sort();
    let mut list = Library::default();
    for path in paths {
        let file = path.display().to_string();
        let id = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let read = std::fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|t| serde_yaml::from_str::<FileEntry>(&t).map_err(|e| e.to_string()))
            .and_then(|f| read_md(kind, Path::new(&f.source)).map(|(_, description)| (f.source, description)));
        match read {
            Ok((source, description)) => list.items.push(Entry { id, description, source, file }),
            Err(message) => list.problems.push(Problem { file, message }),
        }
    }
    Ok(list)
}

/// The sources `paths` stand for.
/// - Skills: a SKILL.md stands for its folder, a folder with a SKILL.md for itself, any other folder for the ones in
///   it that have one (a `.claude/skills` folder).
/// - Commands: a `.md` file for itself, a folder for the `.md` files in it (a `.claude/commands` folder).
fn sources_of(kind: Kind, paths: &[PathBuf]) -> Vec<Result<PathBuf, Problem>> {
    let mut out = Vec::new();
    for path in paths {
        let problem = |message: &str| Err(Problem { file: path.display().to_string(), message: message.into() });
        let inside = |keep: &dyn Fn(&Path) -> bool| -> Vec<PathBuf> {
            let mut found: Vec<PathBuf> =
                std::fs::read_dir(path).map(|r| r.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| keep(p)).collect()).unwrap_or_default();
            found.sort();
            found
        };
        let is_md = |p: &Path| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("md"));
        match kind {
            Kind::Skill if path.is_file() => match (path.file_name().and_then(|n| n.to_str()), path.parent()) {
                (Some(n), Some(parent)) if n.eq_ignore_ascii_case("SKILL.md") => out.push(Ok(parent.to_path_buf())),
                _ => out.push(problem("Not a skill: pick its SKILL.md or its folder")),
            },
            Kind::Skill if path.join("SKILL.md").is_file() => out.push(Ok(path.clone())),
            Kind::Skill => {
                let found = inside(&|p| p.join("SKILL.md").is_file());
                if found.is_empty() {
                    out.push(problem("No skill here: no SKILL.md in it nor in its folders"));
                }
                out.extend(found.into_iter().map(Ok));
            }
            Kind::Command if path.is_file() => out.push(if is_md(path) { Ok(path.clone()) } else { problem("Not a command: a command is a .md file") }),
            Kind::Command => {
                let found = inside(&|p| is_md(p));
                if found.is_empty() {
                    out.push(problem("No command here: no .md file in it"));
                }
                out.extend(found.into_iter().map(Ok));
            }
        }
    }
    out
}

/// What an import did: the ones it added, and the sources it didn't take, with why.
#[derive(Serialize, Default, Debug)]
pub struct Imported {
    pub added: Vec<String>,
    pub problems: Vec<Problem>,
}

/// Adds skills or commands from their sources (see `sources_of`). A skill is named after its SKILL.md `name`, else its
/// folder; a command after its file, as Claude Code does (its `name` is a title). One whose name is taken is left out,
/// and one already added from the same source passes quietly.
pub fn import(kind: Kind, dir: &Path, paths: &[PathBuf]) -> std::io::Result<Imported> {
    std::fs::create_dir_all(dir)?;
    let mut out = Imported::default();
    for found in sources_of(kind, paths) {
        let found = match found {
            Ok(f) => f,
            Err(p) => {
                out.problems.push(p);
                continue;
            }
        };
        let file = found.display().to_string();
        let source = std::path::absolute(&found).unwrap_or_else(|_| found.clone()).display().to_string();
        let added = read_md(kind, &found).and_then(|(name, _)| {
            let stem = match kind {
                Kind::Skill => found.file_name(),
                Kind::Command => found.file_stem(),
            }
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
            let id = agent::id_from(match kind {
                Kind::Skill => name.as_deref().unwrap_or(&stem),
                Kind::Command => &stem,
            });
            let noun = kind.noun();
            if !agent::valid_id(&id) {
                return Err(format!("`{id}` can't be a {noun}'s name: lowercase letters, digits, - or _, at most 64"));
            }
            let path = dir.join(format!("{id}.yaml"));
            if path.exists() {
                let now = std::fs::read_to_string(&path).ok().and_then(|t| serde_yaml::from_str::<FileEntry>(&t).ok());
                if now.is_some_and(|f| f.source == source) {
                    return Ok(None);
                }
                return Err(format!("A {noun} called `{id}` exists already: left as it is"));
            }
            let text = serde_yaml::to_string(&FileEntry { source: source.clone() }).map_err(|e| e.to_string())?;
            std::fs::write(&path, text).map_err(|e| e.to_string())?;
            Ok(Some(id))
        });
        match added {
            Ok(Some(id)) => out.added.push(id),
            Ok(None) => {}
            Err(message) => out.problems.push(Problem { file, message }),
        }
    }
    Ok(out)
}

/// Forgets a skill or a command: its source stays as it is. Steps that list it can't start until it is back.
pub fn remove(kind: Kind, dir: &Path, id: &str) -> Result<(), String> {
    if !agent::valid_id(id) {
        return Err(format!("Not a {}'s name", kind.noun()));
    }
    std::fs::remove_file(dir.join(format!("{id}.yaml"))).map_err(|_| format!("No such {}", kind.noun()))
}

/// The skills or commands a step lists, as the agent host gets them; a missing one says which.
pub fn for_step(kind: Kind, dir: &Path, ids: &[String]) -> Result<Vec<crate::host::protocol::SkillRef>, String> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let noun = kind.noun();
    let list = load_all(kind, dir).map_err(|e| format!("The {noun}s can't be read: {e}"))?;
    ids.iter()
        .map(|id| match list.get(id) {
            Some(s) => Ok(crate::host::protocol::SkillRef { name: s.id.clone(), path: s.source.clone(), description: s.description.clone() }),
            None => Err(match list.problems.iter().find(|p| Path::new(&p.file).file_stem().is_some_and(|f| f == id.as_str())) {
                Some(p) => format!("The {noun} `{id}` can't be used: {}", p.message),
                None => format!("The {noun} `{id}` isn't in Sprocket: import it (Agents › {}s), or take it off the step", capitalized(noun)),
            }),
        })
        .collect()
}

fn capitalized(word: &str) -> String {
    let mut c = word.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skill(at: &Path, folder: &str, md: &str) -> PathBuf {
        let f = at.join(folder);
        std::fs::create_dir_all(&f).unwrap();
        std::fs::write(f.join("SKILL.md"), md).unwrap();
        f
    }

    #[test]
    fn imports_skill_folders_and_follows_them() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("skills");
        let from = d.path().join(".claude").join("skills");
        let one = skill(&from, "plain-style", "---\nname: plain-style\ndescription: Writes plainly\n---\nBody");
        skill(&from, "Other Folder", "---\ndescription: No name: its folder's\n---\n");
        std::fs::create_dir_all(from.join("not-a-skill")).unwrap();

        // A folder of skills, and the same skill again by its SKILL.md: passes quietly
        let done = import(Kind::Skill, &dir, &[from.clone(), one.join("SKILL.md")]).unwrap();
        assert_eq!(done.added, ["other-folder", "plain-style"]);
        assert!(done.problems.is_empty(), "{:?}", done.problems);
        assert!(import(Kind::Skill, &dir, &[d.path().join("nothing.txt")]).unwrap().problems.len() == 1);

        // Read from the folder each time
        std::fs::write(one.join("SKILL.md"), "---\nname: plain-style\ndescription: Now terser\n---\n").unwrap();
        let list = load_all(Kind::Skill, &dir).unwrap();
        assert_eq!(list.get("plain-style").unwrap().description.as_deref(), Some("Now terser"));

        let refs = for_step(Kind::Skill, &dir, &["plain-style".into()]).unwrap();
        assert_eq!((refs[0].name.as_str(), Path::new(&refs[0].path) == std::path::absolute(&one).unwrap()), ("plain-style", true));
        assert!(for_step(Kind::Skill, &dir, &["nope".into()]).unwrap_err().contains("isn't in Sprocket: import it (Agents › Skills)"));

        // Its folder gone: a problem, and a step that lists it says why
        std::fs::remove_dir_all(&one).unwrap();
        assert!(for_step(Kind::Skill, &dir, &["plain-style".into()]).unwrap_err().contains("can't be used"));
        remove(Kind::Skill, &dir, "plain-style").unwrap();
        assert!(load_all(Kind::Skill, &dir).unwrap().problems.is_empty());
    }

    #[test]
    fn imports_command_files_named_after_their_file() {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("commands");
        let from = d.path().join(".claude").join("commands");
        std::fs::create_dir_all(&from).unwrap();
        // `name` is a title in a command: the file names it. No front matter is fine
        std::fs::write(from.join("scloud-commit.md"), "---\nname: Commit\ndescription: Commits\nallowed-tools:\n  - Bash\n---\nCommit $ARGUMENTS").unwrap();
        std::fs::write(from.join("scloud-review.md"), "# Code Review Command\n").unwrap();
        std::fs::write(from.join("notes.txt"), "not one").unwrap();

        let done = import(Kind::Command, &dir, std::slice::from_ref(&from)).unwrap();
        assert_eq!(done.added, ["scloud-commit", "scloud-review"]);
        assert!(done.problems.is_empty(), "{:?}", done.problems);
        assert!(import(Kind::Command, &dir, &[from.join("notes.txt")]).unwrap().problems[0].message.contains("Not a command"));
        assert!(import(Kind::Command, &dir, &[from.join("scloud-commit.md")]).unwrap().added.is_empty(), "the same file again: quiet");

        let list = load_all(Kind::Command, &dir).unwrap();
        assert_eq!(list.get("scloud-commit").unwrap().description.as_deref(), Some("Commits"));
        assert_eq!(list.get("scloud-review").unwrap().description, None);
        let refs = for_step(Kind::Command, &dir, &["scloud-review".into()]).unwrap();
        assert!(Path::new(&refs[0].path).ends_with("scloud-review.md"));
        assert!(for_step(Kind::Command, &dir, &["nope".into()]).unwrap_err().contains("(Agents › Commands)"));
    }
}
