use anyhow::Result;
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};

use crate::audio;
use crate::config::{self, Config, PersistedConfig};

const SERVER_NAME: &str = "listen-voice-server";
const SERVER_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Run the MCP stdio server loop: read JSON-RPC from stdin, write responses to stdout.
pub async fn run_stdio_server() -> Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let request: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                let err_resp = json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": { "code": -32700, "message": format!("Parse error: {}", e) }
                });
                writeln!(stdout, "{}", err_resp)?;
                stdout.flush()?;
                continue;
            }
        };

        let id = request.get("id").cloned();
        let method = request.get("method").and_then(|m| m.as_str()).unwrap_or("");

        // Notifications (no id) don't get responses
        if id.is_none() {
            continue;
        }

        let result = match method {
            "initialize" => handle_initialize(),
            "tools/list" => handle_tools_list(),
            "tools/call" => handle_tools_call(&request).await,
            _ => Err(json!({ "code": -32601, "message": format!("Method not found: {}", method) })),
        };

        let response = match result {
            Ok(res) => json!({ "jsonrpc": "2.0", "id": id, "result": res }),
            Err(err) => json!({ "jsonrpc": "2.0", "id": id, "error": err }),
        };

        writeln!(stdout, "{}", response)?;
        stdout.flush()?;
    }

    Ok(())
}

fn handle_initialize() -> std::result::Result<Value, Value> {
    Ok(json!({
        "protocolVersion": "2024-11-05",
        "capabilities": { "tools": {} },
        "serverInfo": { "name": SERVER_NAME, "version": SERVER_VERSION }
    }))
}

fn handle_tools_list() -> std::result::Result<Value, Value> {
    Ok(json!({
        "tools": [{
            "name": "listen_voice",
            "description": "Record audio and transcribe using Whisper. Uses VAD (voice activity detection) to auto-stop after silence.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "model": {
                        "type": "string",
                        "enum": ["tiny", "base", "small", "medium", "large"],
                        "description": "Whisper model size. Omit to use ~/.listen/config.json default."
                    },
                    "language": {
                        "type": "string",
                        "enum": ["es", "en", "fr", "de", "it", "pt", "zh", "ja", "ko"],
                        "description": "Language code. Omit to use ~/.listen/config.json default."
                    },
                    "verbose": {
                        "type": "boolean",
                        "default": false,
                        "description": "Enable verbose output"
                    }
                }
            }
        }]
    }))
}

async fn handle_tools_call(request: &Value) -> std::result::Result<Value, Value> {
    let params = request.get("params").unwrap_or(&Value::Null);
    let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");

    if tool_name != "listen_voice" {
        return Err(json!({ "code": -32602, "message": format!("Unknown tool: {}", tool_name) }));
    }

    let args = params.get("arguments").unwrap_or(&Value::Null);
    // Use None when absent so persisted config (~/.listen/config.json) takes effect
    let model = args.get("model").and_then(|v| v.as_str()).map(|s| s.to_string());
    let language = args.get("language").and_then(|v| v.as_str()).map(|s| s.to_string());
    let verbose = args.get("verbose").and_then(|v| v.as_bool()).unwrap_or(false);

    let persisted = PersistedConfig::load().unwrap_or_default();
    let mut app_config = Config::from_args_with_persisted(
        &crate::cli::Args {
            file: None,
            language,
            model,
            signal_mode: false,
            vad: Some(config::VAD_DEFAULT_DURATION),
            codevoice: false,
            fast_mode: false,
            verbose,
            quiet: true,
            json: false,
            output: None,
            status_file: None,
            stdio: false,
        },
        &persisted,
    )
    .map_err(|e| json!({ "code": -32000, "message": format!("Config error: {}", e) }))?;

    app_config.quiet = true;

    // Capture transcription by redirecting to a temp file
    let tmp = std::env::temp_dir().join(format!("listen_mcp_{}.txt", std::process::id()));
    app_config.output_file = Some(tmp.to_string_lossy().to_string());

    match audio::record_and_transcribe(&app_config).await {
        Ok(()) => {
            let text = std::fs::read_to_string(&tmp).unwrap_or_default().trim().to_string();
            let _ = std::fs::remove_file(&tmp);
            Ok(json!({
                "content": [{ "type": "text", "text": if text.is_empty() { "No transcription".to_string() } else { text } }]
            }))
        }
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Ok(json!({
                "content": [{ "type": "text", "text": format!("Error: {}", e) }],
                "isError": true
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_handle_initialize() {
        let result = handle_initialize().unwrap();
        assert_eq!(result["serverInfo"]["name"], SERVER_NAME);
        assert!(result["capabilities"]["tools"].is_object());
    }

    #[test]
    fn test_handle_tools_list() {
        let result = handle_tools_list().unwrap();
        let tools = result["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0]["name"], "listen_voice");
    }

    #[tokio::test]
    async fn test_handle_tools_call_unknown_tool() {
        let request = json!({
            "params": { "name": "unknown_tool", "arguments": {} }
        });
        let result = handle_tools_call(&request).await;
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err["message"].as_str().unwrap().contains("Unknown tool"));
    }
}
