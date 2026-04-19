use std::process::Command;

fn listen_bin() -> String {
    env!("CARGO_BIN_EXE_listen").to_string()
}

#[test]
fn test_help_flag() {
    let output = Command::new(listen_bin())
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.to_lowercase().contains("usage"));
    assert!(stdout.contains("--file"));
    assert!(stdout.contains("--language"));
    assert!(stdout.contains("--model"));
}

#[test]
fn test_version_flag() {
    let output = Command::new(listen_bin())
        .arg("--version")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("listen"));
    assert!(stdout.contains("2.1.0"));
}

#[test]
fn test_help_shows_file_mode() {
    let output = Command::new(listen_bin())
        .arg("-h")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--file") || stdout.contains("-f"));
    assert!(stdout.contains("Transcribe audio from file"));
}

#[test]
fn test_file_not_found() {
    let output = Command::new(listen_bin())
        .arg("-f")
        .arg("/nonexistent/file.mp3")
        .output()
        .expect("Failed to execute command");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.to_lowercase().contains("file not found")
            || stderr.to_lowercase().contains("not found")
    );
}

#[test]
fn test_language_argument() {
    let output = Command::new(listen_bin())
        .arg("--language")
        .arg("en")
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--language"));
}

#[test]
fn test_model_argument() {
    let output = Command::new(listen_bin())
        .arg("--model")
        .arg("tiny")
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--model"));
}

#[test]
fn test_verbose_flag() {
    let output = Command::new(listen_bin())
        .arg("-v")
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--verbose") || stdout.contains("-v"));
}

#[test]
fn test_json_flag() {
    let output = Command::new(listen_bin())
        .arg("-j")
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--json") || stdout.contains("-j"));
}

#[test]
fn test_quiet_flag() {
    let output = Command::new(listen_bin())
        .arg("-q")
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--quiet") || stdout.contains("-q"));
}

#[test]
fn test_vad_flag() {
    let output = Command::new(listen_bin())
        .arg("--vad")
        .arg("2.0")
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--vad"));
}

#[test]
fn test_signal_mode_flag() {
    let output = Command::new(listen_bin())
        .arg("--signal-mode")
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--signal-mode"));
}

#[test]
fn test_fast_mode_flag() {
    let output = Command::new(listen_bin())
        .arg("--fast-mode")
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--fast-mode"));
}

#[test]
fn test_codevoice_flag() {
    let output = Command::new(listen_bin())
        .arg("--codevoice")
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--codevoice"));
}

#[test]
fn test_output_file_flag() {
    let output = Command::new(listen_bin())
        .arg("-o")
        .arg("output.txt")
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--output") || stdout.contains("-o"));
}

#[test]
fn test_status_file_flag() {
    let output = Command::new(listen_bin())
        .arg("--status-file")
        .arg("status.json")
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--status-file"));
}

// --- New integration tests ---

#[test]
fn test_invalid_file_format_error() {
    let tmp = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(tmp.path(), b"not audio data").unwrap();

    let output = Command::new(listen_bin())
        .arg("-f")
        .arg(tmp.path().to_str().unwrap())
        .output()
        .expect("Failed to execute command");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Convert to WAV") || stderr.contains("not supported")
            || stderr.contains("ffmpeg")
    );
}

#[test]
#[ignore] // Requires whisper model downloaded
fn test_file_transcription_wav() {
    use hound::{SampleFormat, WavSpec, WavWriter};

    let tmp = tempfile::NamedTempFile::new().unwrap();
    let spec = WavSpec {
        channels: 1,
        sample_rate: 16000,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };
    let mut writer = WavWriter::create(tmp.path(), spec).unwrap();
    // 1 second of silence
    for _ in 0..16000 {
        writer.write_sample(0i16).unwrap();
    }
    writer.finalize().unwrap();

    let output = Command::new(listen_bin())
        .arg("-f")
        .arg(tmp.path().to_str().unwrap())
        .arg("--quiet")
        .arg("--model")
        .arg("tiny")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
}

#[test]
#[ignore] // Requires whisper model downloaded
fn test_json_output_from_file() {
    use hound::{SampleFormat, WavSpec, WavWriter};

    let tmp = tempfile::NamedTempFile::new().unwrap();
    let spec = WavSpec {
        channels: 1,
        sample_rate: 16000,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };
    let mut writer = WavWriter::create(tmp.path(), spec).unwrap();
    for _ in 0..16000 {
        writer.write_sample(0i16).unwrap();
    }
    writer.finalize().unwrap();

    let output = Command::new(listen_bin())
        .arg("-f")
        .arg(tmp.path().to_str().unwrap())
        .arg("--json")
        .arg("--quiet")
        .arg("--model")
        .arg("tiny")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value = serde_json::from_str(&stdout).expect("Invalid JSON output");
    assert!(parsed.get("transcription").is_some());
    assert!(parsed.get("language").is_some());
    assert!(parsed.get("model").is_some());
}
