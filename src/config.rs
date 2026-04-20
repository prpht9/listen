use crate::cli::{Args, ConfigArgs};
use crate::error::{ListenError, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Audio configuration constants
pub const SAMPLE_RATE: u32 = 16000;
pub const CHANNELS: u16 = 1;
pub const VAD_DEFAULT_DURATION: f32 = 4.0;
pub const VAD_THRESHOLD: f32 = 0.02;

/// Default values for language and model
pub const DEFAULT_LANGUAGE: &str = "es";
pub const DEFAULT_MODEL: &str = "base";

/// Persistent configuration saved to ~/.listen/config.json
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PersistedConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal_mode: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vad_duration: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codevoice: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fast_mode: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verbose: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quiet: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub json: Option<bool>,
}

impl PersistedConfig {
    /// Returns the config directory path (~/.listen/)
    pub fn config_dir() -> std::result::Result<PathBuf, ListenError> {
        let home = dirs::home_dir()
            .ok_or_else(|| ListenError::Config("Could not determine home directory".to_string()))?;
        Ok(home.join(".listen"))
    }

    /// Returns the config file path (~/.listen/config.json)
    pub fn config_file_path() -> std::result::Result<PathBuf, ListenError> {
        Ok(Self::config_dir()?.join("config.json"))
    }

    /// Load config from the default path. Returns default if file doesn't exist.
    pub fn load() -> std::result::Result<Self, ListenError> {
        Self::load_from(&Self::config_file_path()?)
    }

    /// Load config from a specific path. Returns default if file doesn't exist.
    pub fn load_from(path: &Path) -> std::result::Result<Self, ListenError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let contents = std::fs::read_to_string(path)?;
        serde_json::from_str(&contents)
            .map_err(|e| ListenError::Config(format!("Invalid config file: {}", e)))
    }

    /// Save config to the default path.
    pub fn save(&self) -> std::result::Result<(), ListenError> {
        self.save_to(&Self::config_file_path()?)
    }

    /// Save config to a specific path, creating parent directories as needed.
    pub fn save_to(&self, path: &Path) -> std::result::Result<(), ListenError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| ListenError::Config(format!("Failed to serialize config: {}", e)))?;
        std::fs::write(path, json)?;
        Ok(())
    }

    /// Delete the config file at the default path.
    pub fn delete() -> std::result::Result<(), ListenError> {
        let path = Self::config_file_path()?;
        if path.exists() {
            std::fs::remove_file(&path)?;
        }
        Ok(())
    }

    /// Delete the config file at a specific path.
    #[cfg(test)]
    pub fn delete_at(path: &Path) -> std::result::Result<(), ListenError> {
        if path.exists() {
            std::fs::remove_file(path)?;
        }
        Ok(())
    }
}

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
    /// Create config from CLI args only (no persisted config). Keeps backward compat.
    #[cfg(test)]
    pub fn from_args(args: &Args) -> Result<Self> {
        Self::from_args_with_persisted(args, &PersistedConfig::default())
    }

    /// Create config by merging CLI args > persisted config > hardcoded defaults.
    pub fn from_args_with_persisted(args: &Args, persisted: &PersistedConfig) -> Result<Self> {
        let language = args.language.clone()
            .or_else(|| persisted.language.clone())
            .unwrap_or_else(|| DEFAULT_LANGUAGE.to_string());

        let model = args.model.clone()
            .or_else(|| persisted.model.clone())
            .unwrap_or_else(|| DEFAULT_MODEL.to_string());

        // Boolean merge: CLI true wins, otherwise use persisted, otherwise false
        let signal_mode = if args.signal_mode { true } else { persisted.signal_mode.unwrap_or(false) };
        let codevoice = if args.codevoice { true } else { persisted.codevoice.unwrap_or(false) };
        let fast_mode = if args.fast_mode { true } else { persisted.fast_mode.unwrap_or(false) };
        let verbose = if args.verbose { true } else { persisted.verbose.unwrap_or(false) };
        let quiet = if args.quiet { true } else { persisted.quiet.unwrap_or(false) };
        let json = if args.json { true } else { persisted.json.unwrap_or(false) };

        // VAD: CLI > persisted > disabled
        let (vad_enabled, vad_duration) = match (args.vad, persisted.vad_duration) {
            (Some(d), _) => (true, d),
            (None, Some(d)) => (true, d),
            (None, None) => (false, VAD_DEFAULT_DURATION),
        };

        if vad_enabled && vad_duration <= 0.0 {
            return Err(ListenError::Config(
                "VAD duration must be positive".to_string(),
            ));
        }

        Ok(Config {
            language,
            model,
            signal_mode,
            vad_enabled,
            vad_duration,
            vad_threshold: VAD_THRESHOLD,
            codevoice,
            fast_mode,
            verbose,
            quiet,
            json,
            output_file: args.output.clone(),
            status_file: args.status_file.clone(),
            sample_rate: SAMPLE_RATE,
            channels: CHANNELS,
        })
    }
}

/// Handle the `listen config` subcommand.
pub fn handle_config_command(args: &ConfigArgs) -> anyhow::Result<()> {
    if args.show {
        let persisted = PersistedConfig::load()?;
        println!("{}", serde_json::to_string_pretty(&persisted)?);
        return Ok(());
    }

    if args.reset {
        PersistedConfig::delete()?;
        println!("Configuration reset to defaults.");
        return Ok(());
    }

    // Check if any values were provided
    let has_updates = args.language.is_some()
        || args.model.is_some()
        || args.vad.is_some()
        || args.signal_mode
        || args.verbose
        || args.codevoice
        || args.fast_mode
        || args.quiet
        || args.json;

    if !has_updates {
        // No flags given -- show current config
        let persisted = PersistedConfig::load()?;
        println!("{}", serde_json::to_string_pretty(&persisted)?);
        return Ok(());
    }

    let mut persisted = PersistedConfig::load().unwrap_or_default();

    // Set string/numeric values directly
    if let Some(lang) = &args.language {
        persisted.language = Some(lang.clone());
    }
    if let Some(model) = &args.model {
        persisted.model = Some(model.clone());
    }
    if let Some(vad) = args.vad {
        if vad <= 0.0 {
            return Err(anyhow::anyhow!("VAD duration must be positive"));
        }
        persisted.vad_duration = Some(vad);
    }

    // Toggle booleans
    if args.signal_mode {
        persisted.signal_mode = Some(!persisted.signal_mode.unwrap_or(false));
    }
    if args.verbose {
        persisted.verbose = Some(!persisted.verbose.unwrap_or(false));
    }
    if args.codevoice {
        persisted.codevoice = Some(!persisted.codevoice.unwrap_or(false));
    }
    if args.fast_mode {
        persisted.fast_mode = Some(!persisted.fast_mode.unwrap_or(false));
    }
    if args.quiet {
        persisted.quiet = Some(!persisted.quiet.unwrap_or(false));
    }
    if args.json {
        persisted.json = Some(!persisted.json.unwrap_or(false));
    }

    persisted.save()?;
    println!("Configuration saved.");
    println!("{}", serde_json::to_string_pretty(&persisted)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Args;
    use clap::Parser;

    // Helper: parse Args from command line tokens
    fn parse_args(tokens: &[&str]) -> Args {
        // We need to parse via Cli since Args is now flattened
        let cli = crate::cli::Cli::parse_from(tokens);
        cli.args
    }

    // --- Existing tests (updated for Option<String> language/model) ---

    #[test]
    fn test_config_defaults() {
        let args = parse_args(&["listen"]);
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
        let args = parse_args(&["listen", "--vad", "3.0"]);
        let config = Config::from_args(&args).unwrap();

        assert!(config.vad_enabled);
        assert_eq!(config.vad_duration, 3.0);
    }

    #[test]
    fn test_config_with_language() {
        let args = parse_args(&["listen", "--language", "en"]);
        let config = Config::from_args(&args).unwrap();

        assert_eq!(config.language, "en");
    }

    #[test]
    fn test_config_with_model() {
        let args = parse_args(&["listen", "--model", "tiny"]);
        let config = Config::from_args(&args).unwrap();

        assert_eq!(config.model, "tiny");
    }

    #[test]
    fn test_config_verbose() {
        let args = parse_args(&["listen", "--verbose"]);
        let config = Config::from_args(&args).unwrap();

        assert!(config.verbose);
    }

    #[test]
    fn test_config_quiet() {
        let args = parse_args(&["listen", "--quiet"]);
        let config = Config::from_args(&args).unwrap();

        assert!(config.quiet);
    }

    #[test]
    fn test_config_json() {
        let args = parse_args(&["listen", "--json"]);
        let config = Config::from_args(&args).unwrap();

        assert!(config.json);
    }

    #[test]
    fn test_config_signal_mode() {
        let args = parse_args(&["listen", "--signal-mode"]);
        let config = Config::from_args(&args).unwrap();

        assert!(config.signal_mode);
    }

    #[test]
    fn test_config_fast_mode() {
        let args = parse_args(&["listen", "--fast-mode"]);
        let config = Config::from_args(&args).unwrap();

        assert!(config.fast_mode);
    }

    #[test]
    fn test_config_vad_zero_rejected() {
        let args = parse_args(&["listen", "--vad", "0.0"]);
        let result = Config::from_args(&args);

        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("VAD duration must be positive"));
    }

    #[test]
    fn test_config_constants() {
        assert_eq!(SAMPLE_RATE, 16000);
        assert_eq!(CHANNELS, 1);
        assert_eq!(VAD_DEFAULT_DURATION, 4.0);
        assert_eq!(VAD_THRESHOLD, 0.02);
    }

    #[test]
    fn test_config_vad_disabled_default_duration() {
        let args = parse_args(&["listen"]);
        let config = Config::from_args(&args).unwrap();

        assert!(!config.vad_enabled);
        assert_eq!(config.vad_duration, VAD_DEFAULT_DURATION);
    }

    #[test]
    fn test_config_serialization_roundtrip() {
        let args = parse_args(&["listen", "--language", "fr", "--model", "small", "--vad", "5.0"]);
        let config = Config::from_args(&args).unwrap();

        let json = serde_json::to_string(&config).unwrap();
        let deserialized: Config = serde_json::from_str(&json).unwrap();

        assert_eq!(config, deserialized);
    }

    #[test]
    fn test_config_output_file() {
        let args = parse_args(&["listen", "-o", "out.txt"]);
        let config = Config::from_args(&args).unwrap();

        assert_eq!(config.output_file, Some("out.txt".to_string()));
    }

    #[test]
    fn test_config_status_file() {
        let args = parse_args(&["listen", "--status-file", "status.json"]);
        let config = Config::from_args(&args).unwrap();

        assert_eq!(config.status_file, Some("status.json".to_string()));
    }

    // --- PersistedConfig tests ---

    #[test]
    fn test_persisted_config_default() {
        let pc = PersistedConfig::default();
        assert_eq!(pc.language, None);
        assert_eq!(pc.model, None);
        assert_eq!(pc.signal_mode, None);
        assert_eq!(pc.vad_duration, None);
        assert_eq!(pc.verbose, None);
    }

    #[test]
    fn test_persisted_config_serialization_roundtrip() {
        let pc = PersistedConfig {
            language: Some("en".to_string()),
            model: Some("tiny".to_string()),
            vad_duration: Some(3.0),
            verbose: Some(true),
            ..Default::default()
        };
        let json = serde_json::to_string(&pc).unwrap();
        let deserialized: PersistedConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(pc, deserialized);
    }

    #[test]
    fn test_persisted_config_partial_json() {
        let json = r#"{"language": "en"}"#;
        let pc: PersistedConfig = serde_json::from_str(json).unwrap();
        assert_eq!(pc.language, Some("en".to_string()));
        assert_eq!(pc.model, None);
        assert_eq!(pc.verbose, None);
    }

    #[test]
    fn test_persisted_config_unknown_fields_ignored() {
        let json = r#"{"language": "en", "unknown_field": 42}"#;
        // serde default behavior: ignores unknown fields
        let result: std::result::Result<PersistedConfig, _> = serde_json::from_str(json);
        assert!(result.is_ok());
    }

    #[test]
    fn test_persisted_config_save_and_load() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("config.json");

        let pc = PersistedConfig {
            language: Some("fr".to_string()),
            model: Some("small".to_string()),
            ..Default::default()
        };

        pc.save_to(&path).unwrap();
        let loaded = PersistedConfig::load_from(&path).unwrap();
        assert_eq!(pc, loaded);
    }

    #[test]
    fn test_persisted_config_load_missing_file() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("nonexistent.json");

        let pc = PersistedConfig::load_from(&path).unwrap();
        assert_eq!(pc, PersistedConfig::default());
    }

    #[test]
    fn test_persisted_config_delete() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("config.json");

        let pc = PersistedConfig { language: Some("en".to_string()), ..Default::default() };
        pc.save_to(&path).unwrap();
        assert!(path.exists());

        PersistedConfig::delete_at(&path).unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn test_persisted_config_delete_nonexistent() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("nonexistent.json");
        // Should not error
        PersistedConfig::delete_at(&path).unwrap();
    }

    // --- Merge tests ---

    #[test]
    fn test_merge_cli_overrides_persisted() {
        let args = parse_args(&["listen", "-l", "en"]);
        let persisted = PersistedConfig {
            language: Some("fr".to_string()),
            ..Default::default()
        };
        let config = Config::from_args_with_persisted(&args, &persisted).unwrap();
        assert_eq!(config.language, "en");
    }

    #[test]
    fn test_merge_persisted_fills_gaps() {
        let args = parse_args(&["listen"]);
        let persisted = PersistedConfig {
            language: Some("fr".to_string()),
            model: Some("tiny".to_string()),
            ..Default::default()
        };
        let config = Config::from_args_with_persisted(&args, &persisted).unwrap();
        assert_eq!(config.language, "fr");
        assert_eq!(config.model, "tiny");
    }

    #[test]
    fn test_merge_defaults_when_both_absent() {
        let args = parse_args(&["listen"]);
        let persisted = PersistedConfig::default();
        let config = Config::from_args_with_persisted(&args, &persisted).unwrap();
        assert_eq!(config.language, "es");
        assert_eq!(config.model, "base");
    }

    #[test]
    fn test_merge_vad_cli_overrides_persisted() {
        let args = parse_args(&["listen", "--vad", "5.0"]);
        let persisted = PersistedConfig {
            vad_duration: Some(3.0),
            ..Default::default()
        };
        let config = Config::from_args_with_persisted(&args, &persisted).unwrap();
        assert!(config.vad_enabled);
        assert_eq!(config.vad_duration, 5.0);
    }

    #[test]
    fn test_merge_vad_from_persisted() {
        let args = parse_args(&["listen"]);
        let persisted = PersistedConfig {
            vad_duration: Some(3.0),
            ..Default::default()
        };
        let config = Config::from_args_with_persisted(&args, &persisted).unwrap();
        assert!(config.vad_enabled);
        assert_eq!(config.vad_duration, 3.0);
    }

    #[test]
    fn test_merge_boolean_cli_true_overrides_persisted_false() {
        let args = parse_args(&["listen", "--verbose"]);
        let persisted = PersistedConfig {
            verbose: Some(false),
            ..Default::default()
        };
        let config = Config::from_args_with_persisted(&args, &persisted).unwrap();
        assert!(config.verbose);
    }

    #[test]
    fn test_merge_boolean_persisted_true_used_when_cli_absent() {
        let args = parse_args(&["listen"]);
        let persisted = PersistedConfig {
            verbose: Some(true),
            ..Default::default()
        };
        let config = Config::from_args_with_persisted(&args, &persisted).unwrap();
        assert!(config.verbose);
    }

    // --- Toggle tests ---

    #[test]
    fn test_toggle_none_to_true() {
        let mut pc = PersistedConfig::default();
        assert_eq!(pc.verbose, None);
        pc.verbose = Some(!pc.verbose.unwrap_or(false));
        assert_eq!(pc.verbose, Some(true));
    }

    #[test]
    fn test_toggle_true_to_false() {
        let mut pc = PersistedConfig { verbose: Some(true), ..Default::default() };
        pc.verbose = Some(!pc.verbose.unwrap_or(false));
        assert_eq!(pc.verbose, Some(false));
    }

    #[test]
    fn test_toggle_false_to_true() {
        let mut pc = PersistedConfig { verbose: Some(false), ..Default::default() };
        pc.verbose = Some(!pc.verbose.unwrap_or(false));
        assert_eq!(pc.verbose, Some(true));
    }
}
