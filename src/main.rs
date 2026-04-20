mod cli;
mod audio;
mod config;
mod mcp;
mod transcribe;
mod error;

use clap::Parser;
use anyhow::Result;
use std::io::IsTerminal;

#[tokio::main]
async fn main() -> Result<()> {
    // Redirect whisper.cpp / ggml log output away from stderr.
    // With no log_backend/tracing_backend features enabled this is a noop sink.
    whisper_rs::install_logging_hooks();

    let cli = cli::Cli::parse();

    // --stdio: run as MCP server over stdin/stdout
    if cli.args.stdio {
        return mcp::run_stdio_server().await;
    }

    match cli.command {
        Some(cli::Command::Config(config_args)) => {
            config::handle_config_command(&config_args)?;
        }
        None => {
            let persisted = config::PersistedConfig::load().unwrap_or_default();
            let mut app_config = config::Config::from_args_with_persisted(&cli.args, &persisted)?;

            // Auto-quiet when stdout is piped (e.g. MCP server capturing output)
            if !std::io::stdout().is_terminal() {
                app_config.quiet = true;
            }

            // Auto-enable VAD when stdin is not a terminal (no way to press spacebar)
            if !std::io::stdin().is_terminal() && !app_config.vad_enabled && !app_config.signal_mode {
                app_config.vad_enabled = true;
            }

            if app_config.verbose {
                println!("[DEBUG] Configuration: {:?}", app_config);
            }

            match cli.args.file {
                Some(file_path) => {
                    transcribe::transcribe_file(&file_path, &app_config).await?;
                }
                None => {
                    audio::record_and_transcribe(&app_config).await?;
                }
            }
        }
    }

    Ok(())
}
