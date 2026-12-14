use std::io::Read as _;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::services::error::ServiceError;

const POLL_INTERVAL: Duration = Duration::from_millis(20);

#[derive(Clone, Debug)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
}

pub fn run(program: &str, args: &[&str], timeout: Duration) -> Result<CommandOutput, ServiceError> {
    let mut child = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| map_spawn_error(program, error))?;

    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(ServiceError::Io)? {
            break status;
        }
        if started.elapsed() >= timeout {
            _ = child.kill();
            _ = child.wait();
            return Err(ServiceError::Timeout(program.to_string()));
        }
        thread::sleep(POLL_INTERVAL);
    };

    let mut stdout = String::new();
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stdout.take() {
        pipe.read_to_string(&mut stdout).map_err(ServiceError::Io)?;
    }
    if let Some(mut pipe) = child.stderr.take() {
        pipe.read_to_string(&mut stderr).map_err(ServiceError::Io)?;
    }

    Ok(CommandOutput {
        stdout,
        stderr,
        success: status.success(),
    })
}

pub fn run_checked(
    program: &str,
    args: &[&str],
    timeout: Duration,
) -> Result<CommandOutput, ServiceError> {
    let output = run(program, args, timeout)?;
    if output.success {
        Ok(output)
    } else {
        let message = output.stderr.trim();
        if message.is_empty() {
            return Err(ServiceError::CommandFailed(program.to_string()));
        }
        Err(ServiceError::CommandFailed(format!("{program}: {message}")))
    }
}

fn map_spawn_error(program: &str, error: std::io::Error) -> ServiceError {
    match error.kind() {
        std::io::ErrorKind::NotFound => ServiceError::Unavailable(program.to_string()),
        std::io::ErrorKind::PermissionDenied => ServiceError::PermissionDenied(program.to_string()),
        _ => ServiceError::Io(error),
    }
}
