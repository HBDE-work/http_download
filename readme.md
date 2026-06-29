# http_download

Ureq based parallel Download API

```rust
use std::path::Path;

use http_download::DownloadTask;
use http_download::download_parallel;
use http_download::download; // non parallel

fn main() {
    let dest = Path::new("/tmp");

    let tasks = vec![
        DownloadTask::new("https://example.com/a.zip", dest),
        DownloadTask::new("https://example.com/b.zip", dest),
        DownloadTask::new("https://example.com/c.zip", dest),
    ];

    let results = download_parallel(&tasks);

    for result in results {
        match result {
            Ok(path) => println!("Downloaded: {}", path.display()),
            Err(err) => eprintln!("Failed: {err}"),
        }
    }
}

```
