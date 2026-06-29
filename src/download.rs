use std::fs::File;
use std::io;
use std::io::BufWriter;
use std::io::Read;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::thread;

use indicatif::MultiProgress;
use indicatif::ProgressBar;
use indicatif::ProgressStyle;
use ureq::tls::RootCerts;
use ureq::tls::TlsConfig;
use ureq::tls::TlsProvider;

use crate::errors::DownloadError;

const PROGRESS_TEMPLATE: &str = "[{bar:40.green/blue}] {bytes}/{total_bytes} ({eta}) {msg}";

pub struct DownloadTask<'a> {
    pub url: &'a str,
    pub dest: &'a Path,
}

impl<'a> DownloadTask<'a> {
    pub fn new(url: &'a str, dest: &'a (impl AsRef<Path> + ?Sized)) -> Self {
        Self {
            url,
            dest: dest.as_ref(),
        }
    }
}

impl<'a> From<(&'a str, &'a Path)> for DownloadTask<'a> {
    fn from(pair: (&'a str, &'a Path)) -> Self {
        Self {
            url: pair.0,
            dest: pair.1,
        }
    }
}

struct ProgressReader<R> {
    inner: R,
    progbar: ProgressBar,
}

impl<R: Read> Read for ProgressReader<R> {
    #[inline]
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let bytes_read = self.inner.read(buf)?;
        if bytes_read != 0 {
            self.progbar.inc(bytes_read as u64);
        }
        Ok(bytes_read)
    }
}

pub fn download(url: &str, dest: &Path) -> Result<PathBuf, DownloadError> {
    let multi = MultiProgress::new();
    download_with_progress(url, dest, &multi)
}

pub fn download_parallel(tasks: &[DownloadTask<'_>]) -> Vec<Result<PathBuf, DownloadError>> {
    let multi = MultiProgress::new();

    thread::scope(|scope| {
        let handles: Vec<_> = tasks
            .iter()
            .map(|task| scope.spawn(|| download_with_progress(task.url, task.dest, &multi)))
            .collect();

        handles
            .into_iter()
            .map(|handle| handle.join().expect("download thread panicked"))
            .collect()
    })
}

pub fn filename_from_url(url: &str) -> Option<&str> {
    url.split('/').rfind(|s| !s.is_empty())
}

fn download_with_progress(
    url: &str,
    dest: &Path,
    multi: &MultiProgress,
) -> Result<PathBuf, DownloadError> {
    let filename = filename_from_url(url).unwrap_or("download.file");
    let final_file = dest.join(filename);

    let config = ureq::config::Config::builder()
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::Rustls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build();
    let agent: ureq::Agent = config.into();

    let response = agent
        .get(url)
        .call()
        .map_err(|err| io::Error::new(io::ErrorKind::ConnectionRefused, err.to_string()))?;

    let total_size = response
        .headers()
        .get("content-length")
        .and_then(|val| val.to_str().ok())
        .and_then(|val| val.parse::<u64>().ok())
        .unwrap_or(0);

    let progbar = if total_size > 0 {
        multi.add(ProgressBar::new(total_size))
    } else {
        multi.add(ProgressBar::new_spinner())
    };

    progbar.set_style(
        ProgressStyle::with_template(PROGRESS_TEMPLATE)
            .unwrap()
            .progress_chars("##-"),
    );
    progbar.set_message(format!("Download {} -> {}", url, final_file.display()));

    let mut body = response.into_body();
    let mut reader = ProgressReader {
        inner: body.as_reader(),
        progbar: progbar.clone(),
    };

    let file = File::create(&final_file)?;
    let mut writer = BufWriter::new(file);

    let mut buf = [0u8; 64 * 1024];

    loop {
        let bytes_read = reader.read(&mut buf)?;
        if bytes_read == 0 {
            break;
        }
        writer.write_all(&buf[..bytes_read])?;
    }

    writer.flush()?;
    progbar.finish_with_message(format!("{} OK", final_file.display()));

    Ok(final_file)
}
