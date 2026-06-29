use std::fmt;

#[derive(Debug)]
pub enum DownloadError {
    Failed { url: String, reason: String },
    Io(std::io::Error),
    NotFound(String),
}

impl fmt::Display for DownloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DownloadError::Failed { url, reason } => {
                write!(f, "download failed for {url}: {reason}")
            }
            DownloadError::Io(err) => write!(f, "IO error: {err}"),
            DownloadError::NotFound(url) => write!(f, "URL {url} does not exist !"),
        }
    }
}

impl std::error::Error for DownloadError {}

impl From<std::io::Error> for DownloadError {
    fn from(err: std::io::Error) -> Self {
        DownloadError::Io(err)
    }
}
