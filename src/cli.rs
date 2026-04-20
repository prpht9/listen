use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "listen")]
#[command(author = "Guillermo Quinteros <gu.quinteros@gmail.com>")]
#[command(version)]
#[command(about = "Minimal audio transcription tool - 100% on-premise", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    #[command(flatten)]
    pub args: Args,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Manage persistent configuration
    Config(ConfigArgs),
}

#[derive(clap::Args, Debug)]
pub struct Args {
    /// Transcribe audio from file (mp3, wav, m4a, etc.)
    #[arg(short, long, value_name = "FILE")]
    pub file: Option<String>,

    /// Language code (e.g., es, en, fr)
    #[arg(short, long)]
    pub language: Option<String>,

    /// Whisper model (tiny, base, small, medium, large)
    #[arg(short, long)]
    pub model: Option<String>,

    /// Use SIGUSR1 signal to stop recording
    #[arg(long)]
    pub signal_mode: bool,

    /// Auto-stop after N seconds of silence
    #[arg(long, value_name = "SECONDS")]
    pub vad: Option<f32>,

    /// Full-width visual mode for code voice input
    #[arg(long)]
    pub codevoice: bool,

    /// Use faster-whisper for 3-4x speed
    #[arg(long)]
    pub fast_mode: bool,

    /// Verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Suppress UI, output only transcription
    #[arg(short, long)]
    pub quiet: bool,

    /// Output in JSON format
    #[arg(short, long)]
    pub json: bool,

    /// Write transcription to file
    #[arg(short, long, value_name = "FILE")]
    pub output: Option<String>,

    /// Write real-time status to JSON file
    #[arg(long, value_name = "FILE")]
    pub status_file: Option<String>,

    /// Run as MCP stdio server (JSON-RPC over stdin/stdout)
    #[arg(long)]
    pub stdio: bool,
}

#[derive(clap::Args, Debug)]
pub struct ConfigArgs {
    /// Show current configuration
    #[arg(long)]
    pub show: bool,

    /// Reset configuration to defaults
    #[arg(long)]
    pub reset: bool,

    /// Language code (e.g., es, en, fr)
    #[arg(short, long)]
    pub language: Option<String>,

    /// Whisper model (tiny, base, small, medium, large)
    #[arg(short, long)]
    pub model: Option<String>,

    /// VAD silence duration in seconds
    #[arg(long, value_name = "SECONDS")]
    pub vad: Option<f32>,

    /// Toggle signal mode
    #[arg(long)]
    pub signal_mode: bool,

    /// Toggle verbose output
    #[arg(short, long)]
    pub verbose: bool,

    /// Toggle codevoice mode
    #[arg(long)]
    pub codevoice: bool,

    /// Toggle fast mode
    #[arg(long)]
    pub fast_mode: bool,

    /// Toggle quiet mode
    #[arg(short, long)]
    pub quiet: bool,

    /// Toggle JSON output
    #[arg(short, long)]
    pub json: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn test_cli_no_subcommand() {
        let cli = Cli::parse_from(&["listen", "-l", "en"]);
        assert!(cli.command.is_none());
        assert_eq!(cli.args.language, Some("en".to_string()));
    }

    #[test]
    fn test_cli_no_args() {
        let cli = Cli::parse_from(&["listen"]);
        assert!(cli.command.is_none());
        assert_eq!(cli.args.language, None);
        assert_eq!(cli.args.model, None);
    }

    #[test]
    fn test_cli_config_show() {
        let cli = Cli::parse_from(&["listen", "config", "--show"]);
        match cli.command {
            Some(Command::Config(args)) => assert!(args.show),
            _ => panic!("Expected Config subcommand"),
        }
    }

    #[test]
    fn test_cli_config_reset() {
        let cli = Cli::parse_from(&["listen", "config", "--reset"]);
        match cli.command {
            Some(Command::Config(args)) => assert!(args.reset),
            _ => panic!("Expected Config subcommand"),
        }
    }

    #[test]
    fn test_cli_config_set_language() {
        let cli = Cli::parse_from(&["listen", "config", "-l", "fr"]);
        match cli.command {
            Some(Command::Config(args)) => assert_eq!(args.language, Some("fr".to_string())),
            _ => panic!("Expected Config subcommand"),
        }
    }

    #[test]
    fn test_cli_config_multiple_flags() {
        let cli = Cli::parse_from(&["listen", "config", "-l", "es", "-m", "tiny", "--verbose"]);
        match cli.command {
            Some(Command::Config(args)) => {
                assert_eq!(args.language, Some("es".to_string()));
                assert_eq!(args.model, Some("tiny".to_string()));
                assert!(args.verbose);
            }
            _ => panic!("Expected Config subcommand"),
        }
    }
}
