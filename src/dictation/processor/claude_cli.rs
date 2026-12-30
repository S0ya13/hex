//! Fork only: a `claude-agent/<model>` processing model runs the local Claude
//! Code CLI (`claude -p`) under its own sign-in, so no OpenCode service has to
//! be running.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use color_eyre::eyre::{Result, WrapErr, eyre};
use serde::Deserialize;

use super::{Generated, Model};

const PROVIDER: &str = "claude-agent";
const EFFORTS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];
const SYSTEM_PROMPT: &str = "You are a text processor. Follow the instructions in the message \
                             and output only what they ask for.";

pub(crate) fn handles(model: &Model) -> bool {
    model.provider == PROVIDER
}

pub(super) fn generate(
    prompt: &str,
    model: &Model,
    deadline: Duration,
    cancelled: &AtomicBool,
) -> Result<Generated> {
    let lock = crate::policy::Lock::OpenCodeProcessing;
    if crate::policy::Policy::current().locks(lock) {
        return Err(eyre!(lock.refusal()));
    }
    let workspace = crate::app_paths::support_dir()?.join("claude-cli");
    crate::app_paths::create_private_dir(&workspace)?;
    let text = run(&binary()?, &workspace, prompt, model, deadline, cancelled)?;
    Ok(Generated {
        text,
        model: Some(model.clone()),
    })
}

/// Hex started from the Dock has a bare PATH, so the CLI is looked for where
/// its installers put it.
fn binary() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("HEX_CLAUDE_CLI") {
        return Ok(path.into());
    }
    crate::app_paths::home_dir()
        .map(|home| home.join(".local/bin/claude"))
        .into_iter()
        .chain([
            "/opt/homebrew/bin/claude".into(),
            "/usr/local/bin/claude".into(),
        ])
        .find(|path| path.is_file())
        .ok_or_else(|| eyre!("Claude Code CLI isn't installed"))
}

/// One `claude -p` run with no tools, no customizations (CLAUDE.md, hooks,
/// plugins, MCP servers) and no saved session. The prompt goes over stdin.
fn run(
    binary: &Path,
    workspace: &Path,
    prompt: &str,
    model: &Model,
    deadline: Duration,
    cancelled: &AtomicBool,
) -> Result<String> {
    let started = Instant::now();
    let mut command = crate::desktop::background_process::command(binary);
    command
        .args(["-p", "--safe-mode", "--no-session-persistence"])
        .args(["--tools", ""])
        .args(["--output-format", "json"])
        .args(["--system-prompt", SYSTEM_PROMPT])
        .args(["--model", &model.id])
        .current_dir(workspace)
        .env("DISABLE_AUTOUPDATER", "1")
        .env("CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // The claude.ai sign-in, never an API key or the session Hex was started from.
    for name in [
        "ANTHROPIC_API_KEY",
        "ANTHROPIC_AUTH_TOKEN",
        "ANTHROPIC_BASE_URL",
        "CLAUDECODE",
        "CLAUDE_CODE_ENTRYPOINT",
    ] {
        command.env_remove(name);
    }
    if let Some(effort) = model.variant.as_deref().filter(|v| EFFORTS.contains(v)) {
        command.args(["--effort", effort]);
        // A low-effort rewrite is waiting to be pasted: no thinking pass.
        if effort == "low" {
            command.env("MAX_THINKING_TOKENS", "0");
        }
    }

    let mut child = command.spawn().wrap_err("Claude CLI did not start")?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    let prompt = prompt.to_owned();
    // A CLI that exits early closes the pipe; its exit status says why.
    thread::spawn(move || stdin.write_all(prompt.as_bytes()));
    let stdout = read_all(child.stdout.take().expect("stdout is piped"));
    let stderr = read_all(child.stderr.take().expect("stderr is piped"));
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        let stop = if cancelled.load(Ordering::Acquire) {
            Some(eyre!("Claude CLI generation was cancelled"))
        } else if started.elapsed() >= deadline {
            Some(eyre!(
                "Claude CLI generation exceeded {} seconds",
                deadline.as_secs()
            ))
        } else {
            None
        };
        if let Some(reason) = stop {
            let _ = child.kill();
            let _ = child.wait();
            return Err(reason);
        }
        thread::sleep(Duration::from_millis(20));
    };
    answer(
        status.success(),
        &stdout.join().unwrap_or_default(),
        &stderr.join().unwrap_or_default(),
    )
}

fn read_all(mut pipe: impl Read + Send + 'static) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.read_to_end(&mut bytes);
        bytes
    })
}

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    is_error: bool,
    #[serde(default)]
    result: String,
}

fn answer(success: bool, stdout: &[u8], stderr: &[u8]) -> Result<String> {
    match serde_json::from_slice::<Answer>(stdout) {
        Ok(answer) if success && !answer.is_error => Ok(answer.result),
        Ok(answer) => Err(eyre!("Claude CLI failed: {}", first_line(&answer.result))),
        Err(_) => Err(eyre!(
            "Claude CLI failed: {}",
            first_line(&String::from_utf8_lossy(stderr))
        )),
    }
}

/// Enough of an error to name it in a log line.
fn first_line(message: &str) -> String {
    match message.trim().lines().next() {
        Some(line) => line.chars().take(200).collect(),
        None => "no error message".into(),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    fn model(provider: &str, id: &str, variant: Option<&str>) -> Model {
        Model {
            provider: provider.into(),
            id: id.into(),
            variant: variant.map(Into::into),
        }
    }

    /// Runs a shell script standing in for the CLI.
    fn fake(name: &str, script: &str, deadline: Duration, cancel: bool) -> Result<String> {
        let folder =
            std::env::temp_dir().join(format!("hex-claude-cli-{}-{name}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let binary = folder.join("claude");
        fs::write(&binary, format!("#!/bin/sh\n{script}\n")).unwrap();
        fs::set_permissions(&binary, fs::Permissions::from_mode(0o700)).unwrap();
        let result = run(
            &binary,
            &folder,
            "hello",
            &model(PROVIDER, "haiku", Some("low")),
            deadline,
            &AtomicBool::new(cancel),
        );
        fs::remove_dir_all(&folder).unwrap();
        result
    }

    const AMPLE: Duration = Duration::from_secs(20);

    #[test]
    fn only_claude_agent_models_run_the_cli() {
        assert!(handles(&model("claude-agent", "haiku", None)));
        assert!(!handles(&model("anthropic", "claude-haiku-4-5", None)));
    }

    #[test]
    fn the_prompt_goes_over_stdin_and_the_result_comes_back() {
        let script = r#"printf '{"is_error":false,"result":"got %s"}' "$(cat)""#;
        assert_eq!(fake("stdin", script, AMPLE, false).unwrap(), "got hello");
    }

    #[test]
    fn a_low_variant_asks_for_low_effort_without_thinking() {
        let script = r#"cat >/dev/null
case " $* " in *" --model haiku --effort low "*) ;; *) exit 9 ;; esac
printf '{"result":"%s"}' "$MAX_THINKING_TOKENS""#;
        assert_eq!(fake("effort", script, AMPLE, false).unwrap(), "0");
    }

    #[test]
    fn a_cli_error_is_reported_by_its_first_line() {
        let script = r#"cat >/dev/null
printf '{"is_error":true,"result":"Not logged in\\nmore"}'
exit 1"#;
        let error = fake("error", script, AMPLE, false).unwrap_err();
        assert_eq!(error.to_string(), "Claude CLI failed: Not logged in");
        let error = fake(
            "stderr",
            "cat >/dev/null; echo boom >&2; exit 2",
            AMPLE,
            false,
        );
        assert_eq!(error.unwrap_err().to_string(), "Claude CLI failed: boom");
    }

    #[test]
    fn a_slow_or_cancelled_run_is_killed() {
        let started = Instant::now();
        let slow = fake("slow", "exec sleep 30", Duration::from_secs(1), false);
        assert!(slow.unwrap_err().to_string().contains("exceeded"));
        let cancelled = fake("cancel", "exec sleep 30", AMPLE, true);
        assert!(cancelled.unwrap_err().to_string().contains("cancelled"));
        assert!(started.elapsed() < Duration::from_secs(10));
    }

    #[test]
    #[ignore = "calls the installed Claude Code CLI"]
    fn the_installed_cli_answers_a_summary_request() {
        let started = Instant::now();
        let text = run(
            &binary().unwrap(),
            &std::env::temp_dir(),
            "Transcript: we agreed to ship on Friday.\n\nAnswer with only a JSON object shaped \
             like {\"title\": \"...\", \"summary\": \"...\"}.",
            &model(PROVIDER, "opus", None),
            Duration::from_secs(120),
            &AtomicBool::new(false),
        )
        .unwrap();
        println!("{:?} {text}", started.elapsed());
        assert!(text.contains("\"title\""));
    }
}
