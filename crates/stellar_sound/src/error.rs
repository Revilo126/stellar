#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("failed to read audio file: {0}")]
    Io(#[from] std::io::Error),

    #[error("could not decode audio: {0}")]
    Decode(String),

    #[error("audio output initialization failed: {0}")]
    Output(String),

    #[error("invalid audio data: {0}")]
    InvalidData(&'static str),
}
