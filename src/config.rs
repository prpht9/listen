use crate::cli::Args;
use crate::error::{ListenError, Result};
use serde::{Deserialize, Serialize};

/// Audio configuration constants
pub const SAMPLE_RATE: u32 = 16000;
pub const CHANNELS: u16 = 1;
pub const VAD_DEFAULT_DURATION: f32 = 2.0;
pub const VAD_THRESHOLD: f32 = 0.02;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub language: String,
    pub model: String,
    pub signal_mode: bool,
    pub vad_enabled: bool,
    pub vad_duration: f32,
    pub vad_threshold: f32,
    pub codevoice: bool,
    pub fast_mode: bool,
    pub verbose: bool,
    pub quiet: bool,
    pub json: bool,
    pub output_file: Option<String>,
    pub status_file: Option<String>,
    pub sample_rate: u32,
    pub channels: u16,
}

impl Config {
    pub fn from_args(args: &Args) -> Result<Self> {
        let vad_enabled = args.vad.is_some();
        let vad_duration = args.vad.unwrap_or(VAD_DEFAULT_DURATION);

        if vad_enabled && vad_duration <= 0.0 {
            return Err(ListenError::Config(
                "VAD duration must be positive".to_string(),
            ));
        }

        Ok(Config {
            language: args.language.clone(),
            model: args.model.clone(),
            signal_mode: args.signal_mode,
            vad_enabled,
            vad_duration,
            vad_threshold: VAD_THRESHOLD,
            codevoice: args.codevoice,
            fast_mode: args.fast_mode,
            verbose: args.verbose,
            quiet: args.quiet,
            json: args.json,
            output_file: args.output.clone(),
            status_file: args.status_file.clone(),
            sample_rate: SAMPLE_RATE,
            channels: CHANNELS,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Args;
    use clap::Parser;

    #[test]
    fn test_config_defaults() {
        let args = Args::parse_from(&["listen"]);
        let config = Config::from_args(&args).unwrap();

        assert_eq!(config.language, "es");
        assert_eq!(config.model, "base");
        assert!(!config.vad_enabled);
        assert!(!config.signal_mode);
        assert!(!config.quiet);
        assert!(!config.verbose);
    }

    #[test]
    fn test_config_with_vad() {
        let args = Args::parse_from(&["listen", "--vad", "3.0"]);
        let config = Config::from_args(&args).unwrap();

        assert!(config.vad_enabled);
        assert_eq!(config.vad_duration, 3.0);
    }

    #[test]
    fn test_config_with_language() {
        let args = Args::parse_from(&["listen", "--language", "en"]);
        let config = Config::from_args(&args).unwrap();

        assert_eq!(config.language, "en");
    }

    #[test]
    fn test_config_with_model() {
        let args = Args::parse_from(&["listen", "--model", "tiny"]);
        let config = Config::from_args(&args).unwrap();

        assert_eq!(config.model, "tiny");
    }

    #[test]
    fn test_config_verbose() {
        let args = Args::parse_from(&["listen", "--verbose"]);
        let config = Config::from_args(&args).unwrap();

        assert!(config.verbose);
    }

    #[test]
    fn test_config_quiet() {
        let args = Args::parse_from(&["listen", "--quiet"]);
        let config = Config::from_args(&args).unwrap();

        assert!(config.quiet);
    }

    #[test]
    fn test_config_json() {
        let args = Args::parse_from(&["listen", "--json"]);
        let config = Config::from_args(&args).unwrap();

        assert!(config.json);
    }

    #[test]
    fn test_config_signal_mode() {
        let args = Args::parse_from(&["listen", "--signal-mode"]);
        let config = Config::from_args(&args).unwrap();

        assert!(config.signal_mode);
    }

    #[test]
    fn test_config_fast_mode() {
        let args = Args::parse_from(&["listen", "--fast-mode"]);
        let config = Config::from_args(&args).unwrap();

        assert!(config.fast_mode);
    }

    #[test]
    fn test_config_vad_zero_rejected() {
        let args = Args::parse_from(&["listen", "--vad", "0.0"]);
        let result = Config::from_args(&args);

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("VAD duration must be positive"));
    }

    #[test]
    fn test_config_constants() {
        assert_eq!(SAMPLE_RATE, 16000);
        assert_eq!(CHANNELS, 1);
        assert_eq!(VAD_DEFAULT_DURATION, 2.0);
        assert_eq!(VAD_THRESHOLD, 0.02);
    }

    #[test]
    fn test_config_vad_disabled_default_duration() {
        let args = Args::parse_from(&["listen"]);
        let config = Config::from_args(&args).unwrap();

        assert!(!config.vad_enabled);
        assert_eq!(config.vad_duration, VAD_DEFAULT_DURATION);
    }

    #[test]
    fn test_config_serialization_roundtrip() {
        let args = Args::parse_from(&["listen", "--language", "fr", "--model", "small", "--vad", "5.0"]);
        let config = Config::from_args(&args).unwrap();

        let json = serde_json::to_string(&config).unwrap();
        let deserialized: Config = serde_json::from_str(&json).unwrap();

        assert_eq!(config, deserialized);
    }

    #[test]
    fn test_config_output_file() {
        let args = Args::parse_from(&["listen", "-o", "out.txt"]);
        let config = Config::from_args(&args).unwrap();

        assert_eq!(config.output_file, Some("out.txt".to_string()));
    }

    #[test]
    fn test_config_status_file() {
        let args = Args::parse_from(&["listen", "--status-file", "status.json"]);
        let config = Config::from_args(&args).unwrap();

        assert_eq!(config.status_file, Some("status.json".to_string()));
    }
}
