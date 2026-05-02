use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

#[derive(Debug, Serialize)]
struct SidecarRequest {
    id: String,
    cmd: String,
    args: Value,
}

#[derive(Debug, Deserialize)]
struct SidecarResponse {
    id: String,
    ok: bool,
    data: Option<Value>,
    error: Option<String>,
}

pub struct PythonSidecar {
    stdin: ChildStdin,
    reader: BufReader<ChildStdout>,
    _child: Child,
}

impl PythonSidecar {
    pub fn spawn(python_bin: &str, sidecar_path: &str) -> Result<Self, String> {
        let mut child = Command::new(python_bin)
            .arg(sidecar_path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit()) // logs go to terminal during dev
            .spawn()
            .map_err(|e| format!("Failed to spawn Python sidecar: {e}"))?;

        let stdin = child.stdin.take().ok_or("No stdin")?;
        let stdout = child.stdout.take().ok_or("No stdout")?;
        let reader = BufReader::new(stdout);

        Ok(Self {
            stdin,
            reader,
            _child: child,
        })
    }

    pub fn call(&mut self, cmd: &str, args: Value) -> Result<Value, String> {
        let id = Uuid::new_v4().to_string();
        let req = SidecarRequest {
            id: id.clone(),
            cmd: cmd.to_string(),
            args,
        };

        // Send request
        let mut line = serde_json::to_string(&req).map_err(|e| e.to_string())?;
        line.push('\n');
        self.stdin
            .write_all(line.as_bytes())
            .map_err(|e| format!("Write error: {e}"))?;
        self.stdin.flush().map_err(|e| format!("Flush error: {e}"))?;

        // Read response
        let mut response_line = String::new();
        self.reader
            .read_line(&mut response_line)
            .map_err(|e| format!("Read error: {e}"))?;

        let resp: SidecarResponse =
            serde_json::from_str(&response_line).map_err(|e| format!("Parse error: {e}"))?;

        if resp.id != id {
            return Err(format!("Response ID mismatch: {} != {}", resp.id, id));
        }

        if resp.ok {
            Ok(resp.data.unwrap_or(Value::Null))
        } else {
            Err(resp.error.unwrap_or_else(|| "Unknown sidecar error".into()))
        }
    }
}

pub struct SidecarState(pub Arc<Mutex<Option<PythonSidecar>>>);