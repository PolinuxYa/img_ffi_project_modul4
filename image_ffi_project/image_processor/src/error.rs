use thiserror::Error;

#[derive(Debug, Error)]
pub enum ImageProcessorError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),
    #[error("Required path does not exist: {0}")]
    MissingPath(String),
    #[error("Failed to load plugin: {0}")]
    PluginLoad(String),
    #[error("Failed to load plugin symbol: {0}")]
    SymbolLoad(String),
    #[error("Failed to rebuild image from processed buffer")]
    InvalidImageBuffer,
    #[error("Invalid RGBA buffer length: expected {expected} bytes, got {actual}")]
    InvalidBufferLength { expected: usize, actual: usize },
    #[error("Invalid params: {0}")]
    InvalidParams(String),
    /// Плагин не смог обработать изображение (например, размеры не помещаются в i32 без переполнения).
    #[error("Plugin processing failed: {0}")]
    PluginProcessing(String),
}
