use std::error::Error;
use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub enum ImageProcessorError {
    Io(std::io::Error),
    Image(image::ImageError),
    MissingPath(String),
    PluginLoad(String),
    SymbolLoad(String),
    InvalidImageBuffer,
    InvalidBufferLength { expected: usize, actual: usize },
    InvalidParams(String),
}

impl Display for ImageProcessorError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::Image(err) => write!(f, "Image error: {err}"),
            Self::MissingPath(path) => write!(f, "Required path does not exist: {path}"),
            Self::PluginLoad(msg) => write!(f, "Failed to load plugin: {msg}"),
            Self::SymbolLoad(msg) => write!(f, "Failed to load plugin symbol: {msg}"),
            Self::InvalidImageBuffer => write!(f, "Failed to rebuild image from processed buffer"),
            Self::InvalidBufferLength { expected, actual } => {
                write!(
                    f,
                    "Invalid RGBA buffer length: expected {expected} bytes, got {actual}"
                )
            }
            Self::InvalidParams(msg) => write!(f, "Invalid params: {msg}"),
        }
    }
}

impl Error for ImageProcessorError {}

impl From<std::io::Error> for ImageProcessorError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<image::ImageError> for ImageProcessorError {
    fn from(value: image::ImageError) -> Self {
        Self::Image(value)
    }
}
