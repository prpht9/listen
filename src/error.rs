use thiserror::Error;

#[derive(Error, Debug)]
pub enum ListenError {
    #[error("Audio error: {0}")]
    Audio(String),

    #[error("Transcription error: {0}")]
    Transcription(String),

    #[error("File error: {0}")]
    File(#[from] std::io::Error),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Signal error: {0}")]
    #[allow(dead_code)]
    Signal(String),
}

pub type Result<T> = std::result::Result<T, ListenError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_error_display() {
        let err = ListenError::Audio("mic failed".to_string());
        assert_eq!(err.to_string(), "Audio error: mic failed");
    }

    #[test]
    fn test_transcription_error_display() {
        let err = ListenError::Transcription("model error".to_string());
        assert_eq!(err.to_string(), "Transcription error: model error");
    }

    #[test]
    fn test_config_error_display() {
        let err = ListenError::Config("bad value".to_string());
        assert_eq!(err.to_string(), "Configuration error: bad value");
    }

    #[test]
    fn test_signal_error_display() {
        let err = ListenError::Signal("SIGUSR1".to_string());
        assert_eq!(err.to_string(), "Signal error: SIGUSR1");
    }

    #[test]
    fn test_from_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "gone");
        let listen_err: ListenError = io_err.into();
        assert!(matches!(listen_err, ListenError::File(_)));
        assert!(listen_err.to_string().contains("gone"));
    }
}
