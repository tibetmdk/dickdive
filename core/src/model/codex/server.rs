//! Runs `codex app-server` and speaks its protocol: one JSON message per line.

use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdout, Command};
use tokio::sync::{mpsc, oneshot};

use crate::settings;

const REPLY_TIMEOUT: Duration = Duration::from_secs(10);

/// Everything that would let the model do more than answer.
const DISABLED: [&str; 14] = [
    "apps",
    "browser_use",
    "code_mode_host",
    "computer_use",
    "goals",
    "hooks",
    "image_generation",
    "multi_agent",
    "plugins",
    "shell_tool",
    "skill_search",
    "tool_suggest",
    "unified_exec",
    "view_image",
];

pub enum Event {
    Text(String),
    Finished,
    Failed(String),
}

pub struct Server {
    link: Arc<Link>,
    /// Ends the program when the assistant ends.
    _process: Child,
}

struct Link {
    outgoing: mpsc::UnboundedSender<String>,
    next_id: AtomicU64,
    pending: Mutex<HashMap<u64, oneshot::Sender<Value>>>,
    turns: Mutex<HashMap<String, mpsc::UnboundedSender<Event>>>,
    is_running: AtomicBool,
}

/// An answer being written. Dropping it early stops the model.
pub struct Turn {
    link: Arc<Link>,
    thread: String,
    id: String,
    events: mpsc::UnboundedReceiver<Event>,
    is_over: bool,
}

impl Server {
    pub async fn start(program: &Path) -> Result<Self> {
        let mut process = command(program)?
            .spawn()
            .with_context(|| format!("{} başlatılamadı", program.display()))?;
        let mut stdin = process.stdin.take().context("Codex'e yazılamıyor")?;
        let stdout = process.stdout.take().context("Codex okunamıyor")?;

        let (outgoing, mut lines) = mpsc::unbounded_channel::<String>();
        tokio::spawn(async move {
            while let Some(line) = lines.recv().await {
                if stdin.write_all(line.as_bytes()).await.is_err() {
                    break;
                }
            }
        });
        let link = Arc::new(Link {
            outgoing,
            next_id: AtomicU64::new(1),
            pending: Mutex::default(),
            turns: Mutex::default(),
            is_running: AtomicBool::new(true),
        });
        tokio::spawn(link.clone().listen(stdout));

        let client = json!({ "name": "dickdive", "title": "dickdive", "version": env!("CARGO_PKG_VERSION") });
        link.call("initialize", json!({ "clientInfo": client }))
            .await?;
        link.send(&json!({ "method": "initialized" }));
        Ok(Self {
            link,
            _process: process,
        })
    }

    pub fn is_running(&self) -> bool {
        self.link.is_running.load(Ordering::Relaxed)
    }

    /// Asks one question in a thread of its own.
    pub async fn ask(&self, thread: Value, effort: &str, input: Value) -> Result<Turn> {
        let started = self.link.call("thread/start", thread).await?;
        let thread = text(&started["thread"]["id"])?;

        let (sender, events) = mpsc::unbounded_channel();
        self.link
            .turns
            .lock()
            .unwrap()
            .insert(thread.clone(), sender);
        let params =
            json!({ "threadId": thread, "effort": effort, "summary": "none", "input": input });
        // Built first, so that the thread is cleaned up even if this fails.
        let mut turn = Turn {
            link: self.link.clone(),
            thread,
            id: String::new(),
            events,
            is_over: false,
        };
        let started = self.link.call("turn/start", params).await?;
        turn.id = text(&started["turn"]["id"])?;
        Ok(turn)
    }
}

impl Turn {
    pub async fn next(&mut self) -> Option<Event> {
        let event = self.events.recv().await;
        self.is_over = !matches!(event, Some(Event::Text(_)));
        event
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.link.turns.lock().unwrap().remove(&self.thread);
        if !self.is_over && !self.id.is_empty() {
            let params = json!({ "threadId": self.thread, "turnId": self.id });
            let id = self.link.next_id.fetch_add(1, Ordering::Relaxed);
            self.link
                .send(&json!({ "id": id, "method": "turn/interrupt", "params": params }));
        }
    }
}

impl Link {
    async fn call(&self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (sender, reply) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, sender);
        self.send(&json!({ "id": id, "method": method, "params": params }));

        let reply = tokio::time::timeout(REPLY_TIMEOUT, reply).await;
        self.pending.lock().unwrap().remove(&id);
        let mut reply = reply
            .with_context(|| format!("Codex cevap vermedi ({method})"))?
            .context("Codex kapandı")?;
        if let Some(error) = reply["error"]["message"].as_str() {
            bail!("Codex: {error}");
        }
        Ok(reply["result"].take())
    }

    fn send(&self, message: &Value) {
        // Fails only when the program has ended, which the reader notices too.
        let _ = self.outgoing.send(format!("{message}\n"));
    }

    async fn listen(self: Arc<Self>, stdout: ChildStdout) {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            if let Ok(message) = serde_json::from_str::<Value>(&line) {
                self.receive(message);
            }
        }
        self.is_running.store(false, Ordering::Relaxed);
        self.pending.lock().unwrap().clear();
        self.turns.lock().unwrap().clear();
    }

    fn receive(&self, message: Value) {
        match (message["id"].as_u64(), message["method"].as_str()) {
            (Some(id), None) => {
                if let Some(sender) = self.pending.lock().unwrap().remove(&id) {
                    let _ = sender.send(message);
                }
            }
            // Codex wants permission for something. It has no business to.
            (Some(id), Some(method)) => {
                tracing::warn!(method, "declined a request from Codex");
                let error = json!({ "code": -32601, "message": "not supported" });
                self.send(&json!({ "id": id, "error": error }));
            }
            (None, Some(method)) => self.notice(method, &message["params"]),
            (None, None) => {}
        }
    }

    fn notice(&self, method: &str, params: &Value) {
        let event = match method {
            "item/agentMessage/delta" => {
                Event::Text(params["delta"].as_str().unwrap_or_default().to_owned())
            }
            "turn/completed" => match params["turn"]["status"].as_str() {
                Some("completed") => Event::Finished,
                _ => Event::Failed(explain(&params["turn"]["error"])),
            },
            _ => return,
        };
        let thread = params["threadId"].as_str().unwrap_or_default();
        if let Some(sender) = self.turns.lock().unwrap().get(thread) {
            let _ = sender.send(event);
        }
    }
}

fn command(program: &Path) -> Result<Command> {
    let mut command = Command::new(program);
    command.arg("app-server");
    let switches = DISABLED
        .iter()
        .map(|feature| format!("features.{feature}=false"));
    let servers = settings::codex_tool_servers()
        .into_iter()
        .map(|name| format!("mcp_servers.{name}.enabled=false"));
    let rest = ["web_search=\"disabled\"", "project_doc_max_bytes=0"].map(str::to_owned);
    for setting in switches.chain(servers).chain(rest) {
        command.args(["-c", &setting]);
    }

    // Codex may be a script that needs the programs installed next to it.
    let folder = program.parent().unwrap_or(Path::new("/"));
    let mut path = folder.as_os_str().to_owned();
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    command
        .env("PATH", path)
        .current_dir(settings::empty_dir()?)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    Ok(command)
}

fn explain(error: &Value) -> String {
    if error.to_string().contains("usageLimitExceeded") {
        return "Codex kullanım hakkın doldu".to_owned();
    }
    let message = error["message"].as_str().unwrap_or("cevap yarıda kaldı");
    format!("Codex: {message}")
}

fn text(value: &Value) -> Result<String> {
    value
        .as_str()
        .map(str::to_owned)
        .context("Codex beklenmedik bir cevap verdi")
}
