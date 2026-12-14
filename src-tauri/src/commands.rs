//! What the UI can ask the core for.

use std::sync::Arc;

use serde::Serialize;
use tauri::State;
use tauri_plugin_opener::OpenerExt;

use crate::error::{AppError, Result};
use crate::engine::{ActivityView, McpServers, RunView, StartRun};
use crate::host::HostState;
use crate::catalog::{self, AgentDraft, Dirs, WorkflowDraft};
use crate::{agent, workflow, ApiCall, Ctx};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    version: &'static str,
    api_address: Option<String>,
    api_error: Option<String>,
    host: HostState,
    data_dir: String,
}

#[tauri::command]
pub fn app_status(ctx: State<'_, Arc<Ctx>>) -> AppStatus {
    let (api_address, api_error) = match ctx.api() {
        Some(Ok(addr)) => (Some(addr), None),
        Some(Err(e)) => (None, Some(e)),
        None => (None, Some("Starting…".into())),
    };
    AppStatus {
        version: env!("CARGO_PKG_VERSION"),
        api_address,
        api_error,
        host: ctx.host.state(),
        data_dir: ctx.data_dir.display().to_string(),
    }
}

#[tauri::command]
pub async fn list_workflows(ctx: State<'_, Arc<Ctx>>) -> Result<workflow::WorkflowList> {
    Ok(workflow::load_all(&ctx.workflows_dir)?)
}

/// Shown only so it can be copied into Tracket's settings.
#[tauri::command]
pub fn api_token(ctx: State<'_, Arc<Ctx>>) -> String {
    ctx.token.clone()
}

#[tauri::command]
pub fn open_data_dir(app: tauri::AppHandle, ctx: State<'_, Arc<Ctx>>) -> Result<()> {
    app.opener()
        .open_path(ctx.data_dir.display().to_string(), None::<&str>)
        .map_err(|e| AppError::new("opener", e.to_string()))
}

#[tauri::command]
pub async fn list_runs(ctx: State<'_, Arc<Ctx>>, ticket: Option<String>, limit: Option<u32>) -> Result<Vec<RunView>> {
    ctx.engine.runs_up_to(ticket.as_deref(), limit.unwrap_or(crate::engine::RUNS_SHOWN).clamp(1, 10_000))
}

/// A run's findings: lists of runs carry only how many there are.
#[tauri::command]
pub async fn run_findings(ctx: State<'_, Arc<Ctx>>, run_id: String) -> Result<Vec<crate::engine::FindingView>> {
    ctx.engine.findings(&run_id)
}

#[tauri::command]
pub async fn start_run(ctx: State<'_, Arc<Ctx>>, request: StartRun) -> Result<RunView> {
    ctx.engine.start_run(request)
}

#[tauri::command]
pub async fn decide_approval(ctx: State<'_, Arc<Ctx>>, id: String, approve: bool, reason: Option<String>) -> Result<()> {
    ctx.engine.decide(&id, approve, reason, "Sprocket")
}

/// A note on a run's board from the person at this computer.
#[tauri::command]
pub async fn post_note(ctx: State<'_, Arc<Ctx>>, run_id: String, body: String, to: Option<String>) -> Result<crate::engine::NoteView> {
    let me = std::env::var("USERNAME").ok().filter(|u| !u.trim().is_empty()).unwrap_or_else(|| "You".into());
    ctx.engine.post_note(&run_id, &me, &body, to.as_deref())
}

#[tauri::command]
pub async fn cancel_run(ctx: State<'_, Arc<Ctx>>, id: String) -> Result<()> {
    ctx.engine.cancel_run(&id, "Sprocket")
}

/// Stops one agent while it works; the rest of the run goes on.
#[tauri::command]
pub async fn stop_job(ctx: State<'_, Arc<Ctx>>, id: String) -> Result<()> {
    ctx.engine.stop_job(&id, "you")
}

/// A message from you to a step's agent, while it works or after.
#[tauri::command]
pub async fn say_to_job(ctx: State<'_, Arc<Ctx>>, id: String, text: String) -> Result<()> {
    ctx.engine.say_to_job(&id, &text)
}

#[tauri::command]
pub async fn retry_job(ctx: State<'_, Arc<Ctx>>, id: String) -> Result<()> {
    ctx.engine.retry_job(&id)
}

#[tauri::command]
pub async fn job_messages(ctx: State<'_, Arc<Ctx>>, id: String) -> Result<Vec<serde_json::Value>> {
    ctx.engine.job_messages(&id)
}

#[tauri::command]
pub async fn activity(ctx: State<'_, Arc<Ctx>>, limit: Option<u32>) -> Result<Vec<ActivityView>> {
    ctx.engine.activity(limit.unwrap_or(30))
}

#[tauri::command]
pub async fn mcp_servers(ctx: State<'_, Arc<Ctx>>) -> Result<McpServers> {
    ctx.engine.mcp_servers()
}

/// The latest calls to the local API (from Tracket, or anything holding the token).
#[tauri::command]
pub fn api_calls(ctx: State<'_, Arc<Ctx>>) -> Vec<ApiCall> {
    ctx.calls()
}

/// Opens a workflow file in the default editor; only files in the workflows folder.
#[tauri::command]
pub fn open_workflow_file(app: tauri::AppHandle, ctx: State<'_, Arc<Ctx>>, file: String) -> Result<()> {
    let path = std::path::Path::new(&file);
    let inside = path
        .canonicalize()
        .ok()
        .zip(ctx.workflows_dir.canonicalize().ok())
        .is_some_and(|(p, dir)| p.starts_with(dir));
    // Or the file a workflow follows
    let followed = || {
        let Ok(list) = workflow::load_all(&ctx.workflows_dir) else { return false };
        let same = |s: &Option<String>| s.as_deref().is_some_and(|s| std::path::Path::new(s) == path);
        list.workflows.iter().any(|w| same(&w.source)) || list.broken.iter().any(|b| same(&b.source))
    };
    if !inside && !followed() {
        return Err(AppError::new("invalid", "Not a file of the workflows folder"));
    }
    app.opener()
        .open_path(file, None::<&str>)
        .map_err(|e| AppError::new("opener", e.to_string()))
}

fn dirs(ctx: &Ctx) -> Dirs {
    Dirs::new(&ctx.workflows_dir)
}

/// The shared agent types, each with the workflows that use it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentListView {
    agents: Vec<agent::SharedAgent>,
    problems: Vec<agent::Problem>,
}

#[tauri::command]
pub async fn list_agents(ctx: State<'_, Arc<Ctx>>) -> Result<AgentListView> {
    let list = agent::load_all(&dirs(&ctx).agents)?;
    Ok(AgentListView { agents: list.agents, problems: list.problems })
}

/// What went wrong for each shared agent type in its latest runs: rejections, refused tool calls, failures,
/// blocking review findings and people's notes. By agent type, newest first.
#[tauri::command]
pub async fn agent_signals(ctx: State<'_, Arc<Ctx>>) -> Result<std::collections::BTreeMap<String, Vec<crate::engine::Signal>>> {
    ctx.engine.signals()
}

/// Starts a review of a shared agent type: one model call that reads its file and its signals, and proposes
/// at most two edits to its instructions. The answer comes later (`agent_proposals`); nothing is applied.
#[tauri::command]
pub async fn review_agent(ctx: State<'_, Arc<Ctx>>, id: String) -> Result<crate::engine::ProposalView> {
    ctx.engine.start_review(&id)
}

/// The latest reviews and what came of them, of one agent type or of all, newest first.
#[tauri::command]
pub async fn agent_proposals(ctx: State<'_, Arc<Ctx>>, agent: Option<String>) -> Result<Vec<crate::engine::ProposalView>> {
    ctx.engine.proposals(agent.as_deref())
}

/// The person at this computer, as the one who decided.
fn me() -> String {
    std::env::var("USERNAME").ok().filter(|u| !u.trim().is_empty()).unwrap_or_else(|| "You".into())
}

/// Applies a pending proposal to its agent type's file: as proposed, or with the instructions (and description)
/// the person wrote instead.
#[tauri::command]
pub async fn apply_proposal(ctx: State<'_, Arc<Ctx>>, id: String, edited: Option<crate::engine::Edited>) -> Result<crate::engine::ProposalView> {
    ctx.engine.apply_proposal(&id, &me(), edited)
}

/// Rejects a pending proposal with a note: the next review of the agent type reads it.
#[tauri::command]
pub async fn reject_proposal(ctx: State<'_, Arc<Ctx>>, id: String, note: String) -> Result<crate::engine::ProposalView> {
    ctx.engine.reject_proposal(&id, &me(), &note)
}

/// Closes a proposal with no note; the signals it read don't come back.
#[tauri::command]
pub async fn dismiss_proposal(ctx: State<'_, Arc<Ctx>>, id: String) -> Result<crate::engine::ProposalView> {
    ctx.engine.dismiss_proposal(&id, &me())
}

/// Puts back the instructions and description an agent type had before its latest applied proposal. Fails with
/// `changed` when the file was edited since, unless `force`: the UI asks first.
#[tauri::command]
pub async fn restore_proposal(ctx: State<'_, Arc<Ctx>>, id: String, force: bool) -> Result<()> {
    ctx.engine.restore_proposal(&id, &me(), force)
}

/// The proposals applied to an agent type, newest first, with the counts of its runs before and after each.
#[tauri::command]
pub async fn agent_changes(ctx: State<'_, Arc<Ctx>>, agent: String) -> Result<Vec<crate::engine::AppliedChange>> {
    ctx.engine.agent_changes(&agent)
}

#[tauri::command]
pub async fn save_workflow(ctx: State<'_, Arc<Ctx>>, id: String, draft: WorkflowDraft) -> Result<workflow::Workflow> {
    catalog::save_workflow(&dirs(&ctx), &id, draft)
}

/// Turns one trigger of a workflow on or off (Connect)
#[tauri::command]
pub async fn set_trigger_on(ctx: State<'_, Arc<Ctx>>, workflow: String, index: usize, on: bool) -> Result<workflow::Workflow> {
    catalog::set_trigger_on(&dirs(&ctx), &workflow, index, on)
}

#[tauri::command]
pub async fn create_workflow(ctx: State<'_, Arc<Ctx>>, name: String) -> Result<workflow::Workflow> {
    catalog::create_workflow(&dirs(&ctx), &name)
}

/// Its past runs stay (they keep the workflow they ran); one still going must end first.
#[tauri::command]
pub async fn delete_workflow(ctx: State<'_, Arc<Ctx>>, id: String) -> Result<()> {
    let going = ctx
        .engine
        .runs(None)?
        .into_iter()
        .any(|r| r.workflow_id == id && matches!(r.state.as_str(), "running" | "waiting" | "interrupted"));
    if going {
        return Err(AppError::new("conflict", "A run of this workflow is still going: cancel it first"));
    }
    catalog::delete_workflow(&dirs(&ctx), &id)
}

/// `create` makes a new one and refuses to replace an existing one.
#[tauri::command]
pub async fn save_agent(ctx: State<'_, Arc<Ctx>>, id: String, draft: AgentDraft, create: bool) -> Result<agent::AgentType> {
    catalog::save_agent(&dirs(&ctx), &id, draft, create)
}

/// Adds shared agent types from files or folders: Claude Code agents (`.md`) and Sprocket's own (`.yaml`).
#[tauri::command]
pub async fn import_agents(ctx: State<'_, Arc<Ctx>>, paths: Vec<String>) -> Result<catalog::ImportedAgents> {
    let paths: Vec<std::path::PathBuf> = paths.into_iter().map(Into::into).collect();
    catalog::import_agents(&dirs(&ctx), &paths)
}

fn library(ctx: &Ctx, kind: crate::skill::Kind) -> std::path::PathBuf {
    kind.dir_next_to(&ctx.workflows_dir)
}

/// The skills steps can be given, read from their folders, and the ones that can't be read.
#[tauri::command]
pub async fn list_skills(ctx: State<'_, Arc<Ctx>>) -> Result<crate::skill::Library> {
    Ok(crate::skill::load_all(crate::skill::Kind::Skill, &library(&ctx, crate::skill::Kind::Skill))?)
}

/// Adds skills from their folders: a skill's folder (or its SKILL.md), or a folder of them such as `.claude/skills`.
#[tauri::command]
pub async fn import_skills(ctx: State<'_, Arc<Ctx>>, paths: Vec<String>) -> Result<crate::skill::Imported> {
    let paths: Vec<std::path::PathBuf> = paths.into_iter().map(Into::into).collect();
    Ok(crate::skill::import(crate::skill::Kind::Skill, &library(&ctx, crate::skill::Kind::Skill), &paths)?)
}

/// Forgets a skill; its folder stays as it is.
#[tauri::command]
pub async fn remove_skill(ctx: State<'_, Arc<Ctx>>, id: String) -> Result<()> {
    crate::skill::remove(crate::skill::Kind::Skill, &library(&ctx, crate::skill::Kind::Skill), &id).map_err(|e| AppError::new("notFound", e))
}

/// `skill` or `command`, as the app names the two libraries.
fn library_kind(kind: &str) -> Result<crate::skill::Kind> {
    match kind {
        "skill" => Ok(crate::skill::Kind::Skill),
        "command" => Ok(crate::skill::Kind::Command),
        _ => Err(AppError::new("invalid", "Not a skill nor a command")),
    }
}

/// A skill's SKILL.md or a command's file, to edit.
#[tauri::command]
pub async fn read_library_text(ctx: State<'_, Arc<Ctx>>, kind: String, id: String) -> Result<crate::skill::Text> {
    let kind = library_kind(&kind)?;
    crate::skill::read_text(kind, &library(&ctx, kind), &id).map_err(|e| AppError::new("notFound", e))
}

/// Writes a skill's or a command's text to its own file; `was` is the text the edit started from.
#[tauri::command]
pub async fn save_library_text(ctx: State<'_, Arc<Ctx>>, kind: String, id: String, text: String, was: String) -> Result<crate::skill::Text> {
    let kind = library_kind(&kind)?;
    crate::skill::save_text(kind, &library(&ctx, kind), &id, &text, &was).map_err(|e| AppError::new("invalid", e))
}

/// The commands steps can be given, read from their files, and the ones that can't be read.
#[tauri::command]
pub async fn list_commands(ctx: State<'_, Arc<Ctx>>) -> Result<crate::skill::Library> {
    Ok(crate::skill::load_all(crate::skill::Kind::Command, &library(&ctx, crate::skill::Kind::Command))?)
}

/// Adds commands from their files: a command's `.md`, or a folder of them such as `.claude/commands`.
#[tauri::command]
pub async fn import_commands(ctx: State<'_, Arc<Ctx>>, paths: Vec<String>) -> Result<crate::skill::Imported> {
    let paths: Vec<std::path::PathBuf> = paths.into_iter().map(Into::into).collect();
    Ok(crate::skill::import(crate::skill::Kind::Command, &library(&ctx, crate::skill::Kind::Command), &paths)?)
}

/// Forgets a command; its file stays as it is.
#[tauri::command]
pub async fn remove_command(ctx: State<'_, Arc<Ctx>>, id: String) -> Result<()> {
    crate::skill::remove(crate::skill::Kind::Command, &library(&ctx, crate::skill::Kind::Command), &id).map_err(|e| AppError::new("notFound", e))
}

/// Adds workflows that follow workflow files (`.yaml`), or the ones in folders.
#[tauri::command]
pub async fn import_workflows(ctx: State<'_, Arc<Ctx>>, paths: Vec<String>) -> Result<catalog::ImportedWorkflows> {
    let paths: Vec<std::path::PathBuf> = paths.into_iter().map(Into::into).collect();
    catalog::import_workflows(&dirs(&ctx), &paths)
}

/// Stops a workflow from following the file it was imported from.
#[tauri::command]
pub async fn unlink_workflow(ctx: State<'_, Arc<Ctx>>, id: String) -> Result<()> {
    catalog::unlink_workflow(&dirs(&ctx), &id)
}

/// Stops a shared agent type from following the Claude Code agent file it was imported from.
#[tauri::command]
pub async fn unlink_agent(ctx: State<'_, Arc<Ctx>>, id: String) -> Result<agent::AgentType> {
    catalog::unlink_agent(&dirs(&ctx), &id)
}

#[tauri::command]
pub async fn delete_agent(ctx: State<'_, Arc<Ctx>>, id: String) -> Result<()> {
    catalog::delete_agent(&dirs(&ctx), &id)?;
    ctx.engine.agent_deleted(&id)
}

#[tauri::command]
pub async fn share_agent(ctx: State<'_, Arc<Ctx>>, workflow: String, id: String) -> Result<agent::AgentType> {
    catalog::share_agent(&dirs(&ctx), &workflow, &id)
}

/// Run now, from the workflow editor: on a repository, with no ticket.
#[tauri::command]
pub async fn run_now(ctx: State<'_, Arc<Ctx>>, workflow: String, folder: String, request: Option<String>) -> Result<RunView> {
    ctx.engine.run_now(&workflow, &folder, request.as_deref())
}

#[tauri::command]
pub async fn trigger_statuses(ctx: State<'_, Arc<Ctx>>, workflow: String) -> Result<Vec<crate::engine::triggers::TriggerStatus>> {
    ctx.engine.trigger_statuses(&workflow)
}

/// The next times a schedule would start a run, while it is being written.
#[tauri::command]
pub fn schedule_preview(expression: String) -> Result<Vec<String>> {
    let cron = workflow::cron(expression.trim()).map_err(|e| AppError::new("invalid", e))?;
    Ok(crate::engine::triggers::next_times(&cron, chrono::Local::now(), 3).iter().map(chrono::DateTime::to_rfc3339).collect())
}

/// Before an update is installed: the installer replaces the agent host exe, which it can't while it runs, and
/// it ends the app without the usual quit. The agents stop; their runs show as interrupted and can be retried.
#[tauri::command]
pub fn stop_agents_for_update(ctx: State<'_, Arc<Ctx>>) {
    log::info!("Stopping the agents to install an update");
    ctx.host.shutdown();
}

/// The settings the core acts on (Settings › General, Notifications, Agents, Local API)
#[tauri::command]
pub fn get_settings(ctx: State<'_, Arc<Ctx>>) -> crate::settings::Settings {
    ctx.settings.get()
}

#[tauri::command]
pub fn set_settings(ctx: State<'_, Arc<Ctx>>, settings: crate::settings::Settings) -> Result<crate::settings::Settings> {
    let saved = ctx.settings.set(settings)?;
    ctx.engine.set_run_budget(saved.run_budget_usd);
    Ok(saved)
}

/// Whether Windows starts Sprocket when you sign in
#[tauri::command]
pub fn get_autostart(app: tauri::AppHandle) -> Result<bool> {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().map_err(|e| AppError::new("internal", e.to_string()))
}

#[tauri::command]
pub fn set_autostart(app: tauri::AppHandle, on: bool) -> Result<bool> {
    use tauri_plugin_autostart::ManagerExt;
    // A development build would have Windows start the build in target/, not the installed Sprocket
    if on && cfg!(debug_assertions) {
        return Err(AppError::new("conflict", "Only the installed Sprocket can start with Windows"));
    }
    let launch = app.autolaunch();
    if on { launch.enable() } else { launch.disable() }.map_err(|e| AppError::new("internal", e.to_string()))?;
    launch.is_enabled().map_err(|e| AppError::new("internal", e.to_string()))
}
