use crate::config::Config;
use crate::error::{ListenError, Result};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};
use std::path::Path;

pub async fn transcribe_file(file_path: &str, config: &Config) -> Result<()> {
    if !Path::new(file_path).exists() {
        return Err(ListenError::File(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("File not found: {}", file_path),
        )));
    }

    if !config.quiet {
        println!("Loading audio from: {}", file_path);
    }

    // Load audio file and convert to f32 samples
    let audio_data = load_audio_file(file_path)?;

    let transcription = transcribe_buffer(&audio_data, config).await?;

    output_result(&transcription, config)?;

    Ok(())
}

pub async fn transcribe_buffer(samples: &[f32], config: &Config) -> Result<String> {
    if config.verbose {
        println!("[DEBUG] Loading whisper model: {}", config.model);
    }

    // Load whisper model
    let model_path = get_model_path(&config.model)?;

    let ctx = WhisperContext::new_with_params(
        &model_path,
        WhisperContextParameters::default(),
    )
    .map_err(|e| ListenError::Transcription(format!("Failed to load model: {:?}", e)))?;

    if config.verbose {
        println!("[DEBUG] Model loaded, transcribing {} samples", samples.len());
    }

    // Create parameters
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });

    // Set language
    params.set_language(Some(&config.language));
    params.set_print_progress(config.verbose);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);

    // Create a mutable state
    let mut state = ctx.create_state()
        .map_err(|e| ListenError::Transcription(format!("Failed to create state: {:?}", e)))?;

    // Run transcription
    state
        .full(params, samples)
        .map_err(|e| ListenError::Transcription(format!("Transcription failed: {:?}", e)))?;

    // Collect all text from segments using iterator
    let mut transcription = String::new();

    for segment in state.as_iter() {
        transcription.push_str(&format!("{}", segment));
    }

    Ok(transcription.trim().to_string())
}

fn load_audio_file(file_path: &str) -> Result<Vec<f32>> {
    // Try to read as WAV first
    if let Ok(mut reader) = hound::WavReader::open(file_path) {
        let spec = reader.spec();

        if spec.sample_rate != 16000 {
            return Err(ListenError::Audio(format!(
                "Audio must be 16kHz, got {}Hz. Use ffmpeg to convert:\n  \
                 ffmpeg -i {} -ar 16000 -ac 1 output.wav",
                spec.sample_rate, file_path
            )));
        }

        let samples: Vec<f32> = reader
            .samples::<i16>()
            .map(|s| s.unwrap() as f32 / 32768.0)
            .collect();

        return Ok(samples);
    }

    // For non-WAV files, user needs to convert first
    Err(ListenError::Audio(format!(
        "File format not supported directly. Convert to WAV first:\n  \
         ffmpeg -i {} -ar 16000 -ac 1 -f wav output.wav",
        file_path
    )))
}

fn get_model_path(model_name: &str) -> Result<String> {
    // Check for model in common locations
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());

    let candidates = vec![
        format!("{}/.cache/whisper/ggml-{}.bin", home, model_name),
        format!("/usr/share/whisper/ggml-{}.bin", model_name),
        format!("./models/ggml-{}.bin", model_name),
    ];

    for path in candidates {
        if Path::new(&path).exists() {
            return Ok(path);
        }
    }

    Err(ListenError::Config(format!(
        "Whisper model '{}' not found. Download it first:\n  \
         wget https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-{}.bin \\\n  \
         -P ~/.cache/whisper/",
        model_name, model_name
    )))
}

fn output_result(text: &str, config: &Config) -> Result<()> {
    if config.json {
        let output = serde_json::json!({
            "transcription": text,
            "language": config.language,
            "model": config.model,
        });
        println!("{}", serde_json::to_string_pretty(&output).unwrap());
    } else {
        println!("{}", text);
    }

    // Write to file if specified
    if let Some(output_file) = &config.output_file {
        std::fs::write(output_file, text)?;

        if !config.quiet {
            eprintln!("Saved to: {}", output_file);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Cli;
    use clap::Parser;
    use hound::{SampleFormat, WavSpec, WavWriter};
    use tempfile::NamedTempFile;

    fn test_config() -> Config {
        let cli = Cli::parse_from(&["listen", "--quiet"]);
        Config::from_args(&cli.args).unwrap()
    }

    fn create_test_wav(sample_rate: u32, samples: &[i16]) -> NamedTempFile {
        let tmp = NamedTempFile::new().unwrap();
        let spec = WavSpec {
            channels: 1,
            sample_rate,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        let mut writer = WavWriter::create(tmp.path(), spec).unwrap();
        for &s in samples {
            writer.write_sample(s).unwrap();
        }
        writer.finalize().unwrap();
        tmp
    }

    // --- load_audio_file ---

    #[test]
    fn test_load_valid_wav() {
        let samples: Vec<i16> = vec![0, 16384, -16384, 32767];
        let tmp = create_test_wav(16000, &samples);

        let result = load_audio_file(tmp.path().to_str().unwrap()).unwrap();
        assert_eq!(result.len(), 4);
        assert!((result[0] - 0.0).abs() < 1e-4);
        assert!((result[1] - 0.5).abs() < 1e-4);
        assert!((result[2] - (-0.5)).abs() < 1e-4);
        assert!((result[3] - (32767.0 / 32768.0)).abs() < 1e-4);
    }

    #[test]
    fn test_load_wrong_sample_rate() {
        let tmp = create_test_wav(44100, &[0, 100, 200]);

        let result = load_audio_file(tmp.path().to_str().unwrap());
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("16kHz"));
    }

    #[test]
    fn test_load_non_wav() {
        let tmp = NamedTempFile::new().unwrap();
        std::fs::write(tmp.path(), b"not a wav file").unwrap();

        let result = load_audio_file(tmp.path().to_str().unwrap());
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("not supported"));
    }

    #[test]
    fn test_load_nonexistent() {
        let result = load_audio_file("/nonexistent/path.wav");
        assert!(result.is_err());
    }

    // --- get_model_path ---

    #[test]
    fn test_model_found_in_cache() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let cache_dir = tmp_dir.path().join(".cache").join("whisper");
        std::fs::create_dir_all(&cache_dir).unwrap();
        std::fs::write(cache_dir.join("ggml-tiny.bin"), b"fake model").unwrap();

        // Temporarily set HOME
        let original_home = std::env::var("HOME").ok();
        std::env::set_var("HOME", tmp_dir.path());

        let result = get_model_path("tiny");

        // Restore HOME
        if let Some(home) = original_home {
            std::env::set_var("HOME", home);
        }

        assert!(result.is_ok());
        assert!(result.unwrap().contains("ggml-tiny.bin"));
    }

    #[test]
    fn test_model_not_found() {
        let tmp_dir = tempfile::tempdir().unwrap();

        let original_home = std::env::var("HOME").ok();
        std::env::set_var("HOME", tmp_dir.path());

        let result = get_model_path("nonexistent_model_xyz");

        if let Some(home) = original_home {
            std::env::set_var("HOME", home);
        }

        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("not found") || err.contains("Download"));
    }

    #[test]
    #[ignore] // Fragile: depends on CWD
    fn test_model_local_dir() {
        let tmp_dir = tempfile::tempdir().unwrap();
        let models_dir = tmp_dir.path().join("models");
        std::fs::create_dir_all(&models_dir).unwrap();
        std::fs::write(models_dir.join("ggml-base.bin"), b"fake").unwrap();

        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(tmp_dir.path()).unwrap();

        let result = get_model_path("base");

        std::env::set_current_dir(original_dir).unwrap();

        assert!(result.is_ok());
    }

    // --- output_result ---

    #[test]
    fn test_result_writes_file() {
        let tmp = NamedTempFile::new().unwrap();
        let path = tmp.path().to_str().unwrap().to_string();

        let mut config = test_config();
        config.output_file = Some(path.clone());

        output_result("transcription text", &config).unwrap();

        let contents = std::fs::read_to_string(&path).unwrap();
        assert_eq!(contents, "transcription text");
    }

    #[test]
    fn test_result_no_file() {
        let mut config = test_config();
        config.output_file = None;

        let result = output_result("text", &config);
        assert!(result.is_ok());
    }
}
