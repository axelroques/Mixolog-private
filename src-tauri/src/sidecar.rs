use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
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
    #[serde(default)]
    ok: bool,
    data: Option<Value>,
    error: Option<String>,
    // Progress fields
    #[serde(default)]
    progress: bool,
    #[serde(default)]
    pct: f64,
    #[serde(default)]
    status: String,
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

        Ok(Self { stdin, reader, _child: child })
    }

    /// Simple call — reads exactly one response line (no progress).
    pub fn call(&mut self, cmd: &str, args: Value) -> Result<Value, String> {
        let id = self.send_request(cmd, args)?;
 
        loop {
            let mut line = String::new();
            self.reader.read_line(&mut line).map_err(|e| format!("Read error: {e}"))?;
            let resp: SidecarResponse =
                serde_json::from_str(&line).map_err(|e| format!("Parse error: {e}"))?;
            if resp.id != id { continue; }
            if resp.progress  { continue; } // skip stray progress lines
            if resp.ok { return Ok(resp.data.unwrap_or(Value::Null)); }
            return Err(resp.error.unwrap_or_else(|| "Unknown error".into()));
        }
    }
 
    /// Streaming call — invokes `on_progress` for each progress line,
    /// then returns the final result.
    pub fn call_streaming<F>(
        &mut self,
        cmd: &str,
        args: Value,
        mut on_progress: F,
    ) -> Result<Value, String>
    where
        F: FnMut(f64, &str),
    {
        let id = self.send_request(cmd, args)?;
 
        loop {
            let mut line = String::new();
            self.reader.read_line(&mut line).map_err(|e| format!("Read error: {e}"))?;
            if line.is_empty() {
                return Err("Sidecar closed connection".into());
            }
            let resp: SidecarResponse =
                serde_json::from_str(&line).map_err(|e| format!("Parse error: {e}"))?;
            if resp.id != id { continue; }
            if resp.progress {
                on_progress(resp.pct, &resp.status);
                continue;
            }
            if resp.ok { return Ok(resp.data.unwrap_or(Value::Null)); }
            return Err(resp.error.unwrap_or_else(|| "Unknown error".into()));
        }
    }
 
    fn send_request(&mut self, cmd: &str, args: Value) -> Result<String, String> {
        let id = Uuid::new_v4().to_string();
        let req = SidecarRequest { id: id.clone(), cmd: cmd.to_string(), args };
        let mut line = serde_json::to_string(&req).map_err(|e| e.to_string())?;
        line.push('\n');
        self.stdin.write_all(line.as_bytes()).map_err(|e| format!("Write error: {e}"))?;
        self.stdin.flush().map_err(|e| format!("Flush error: {e}"))?;
        Ok(id)
    }
}

pub struct SidecarState(pub Arc<Mutex<Option<PythonSidecar>>>);