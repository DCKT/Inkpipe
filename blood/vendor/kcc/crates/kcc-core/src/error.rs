use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("unsupported input: {0}")]
    UnsupportedInput(PathBuf),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("zip: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("rar: {0}")]
    Rar(String),
    #[error("image: {0}")]
    Image(#[from] image::ImageError),
    #[error("unknown profile: {0}")]
    UnknownProfile(String),
    #[error("no readable pages in input")]
    NoPages,
}

pub type Result<T> = std::result::Result<T, Error>;
