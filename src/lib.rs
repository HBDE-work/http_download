mod download;
mod errors;

pub use download::DownloadTask;
pub use download::download;
pub use download::download_parallel;
pub use download::filename_from_url;
