use anyhow::anyhow;
use bytes::Bytes;
use reqwest::{Client, Response, header::HeaderMap};
use std::io::ErrorKind;
use std::path::Path;
use tokio::fs::File;
use tokio::fs::OpenOptions;
use tokio::io::AsyncWriteExt;

pub const MAX_FILE_NAME_ATTEMPTS: usize = 1000;

/// Writes the image at `url` to a file with `filename`. Uses the GET request headers to
/// determine the file extension. Returns the name of the written file. If there is some IO error,
/// or writing fails after MAX_FILE_NAME_ATTEMPTS writes, then an error is propagated.
pub async fn fetch_and_write(
    cli: &Client,
    url: &str,
    filename: &str,
) -> Result<String, anyhow::Error> {
    // Get the response from the url.
    let res = cli.get(url).send().await?;

    // Fetch the image bytes and extension.
    let (b, extension) = fetch_image_data(res).await?;

    write_bytes(filename, extension, b).await
}

/// Attempts to write the bytes in `b` to a file with the name `filename` and extension
/// `extension`. If that file already exists, it tries again for MAX_FILE_NAME_ATTEMPTS
/// before erroring. Todo: Unit tests.
async fn write_bytes(
    filename: &str,
    extension: Option<&str>,
    b: Bytes,
) -> Result<String, anyhow::Error> {
    // Filepath parent (such as `images/`)
    let parent = Path::new(filename).parent();

    // Create the parent if not done already.
    if let Some(p) = parent {
        tokio::fs::create_dir_all(p).await?;
    }

    // Only try so many attempts before failing.
    for attempt in 0..MAX_FILE_NAME_ATTEMPTS {
        // Candidate file name, [filename] ([attempt]).[extension].
        let file = candidate_file_name(filename, extension, attempt);

        // Create a new file if it doesn't exist, or error if it does.
        let result = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&file)
            .await;

        // If the file opens okay, put it into `handle`. Otherwise, if it already exists, go to the
        // next attempt. If there is some other problem, propagate the error.
        let handle = match result {
            Ok(f) => f,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        };

        // Result of writing the file to disk.
        let write_result = write_and_flush(handle, &b).await;

        // If the write failed, remove the partially written file (so it does not seem to be takem)
        // and report the writing error.
        if let Err(e) = write_result {
            let _ = tokio::fs::remove_file(file).await;
            return Err(e.into());
        }
        return Ok(file);
    }

    // If all attempts fail, report that.
    Err(anyhow!(
        "Failed to write file {filename} after {MAX_FILE_NAME_ATTEMPTS} attempts."
    ))
}

/// Uses a Response's HeaderMap to determine the extension of it's file. Does not add the leading
/// ".".
fn extension_from_headers(heads: &HeaderMap) -> Option<&'static str> {
    heads
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(get_file_extension)
}

/// Returns the file extension contained in the "content-type" header. Expects the header to
/// contain: [something]/[extension], which is used by Bluesky. Also can parse that followed by a
/// semicolon and other data.
fn get_file_extension(txt: &str) -> Option<&'static str> {
    let extension = txt
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();

    // Currently supported file extensions.
    match extension.as_str() {
        "image/jpeg" => Some("jpeg"),
        "image/png" => Some("png"),
        "image/webp" => Some("webp"),
        _ => None,
    }
}

/// If the Response in `res` does not have an error status, and the body can be converted into
/// bytes, returns Ok(Body, Some(File Extension)) if no file extension is found, that item is None.
/// Errors if the response has an Error status, or it's bytes cannot be accessed.
async fn fetch_image_data(res: Response) -> Result<(Bytes, Option<&'static str>), anyhow::Error> {
    let res = res.error_for_status()?;

    // Find the extension.
    let extension = extension_from_headers(res.headers());

    let b = res.bytes().await?;

    Ok((b, extension))
}

/// Returns a candidate file name with a given handle. If `ext` is none, the file will have no
/// listed extension. If attempt is 0, then the file will not have anything added to it. Otherwise,
/// the file has (attempt) added before the extension. So a maximal filename will look like:
/// [handle] ([attempt])[extension]. Expects the extension to not have a leading ".".
fn candidate_file_name(handle: &str, ext: Option<&str>, attempt: usize) -> String {
    let extension = match ext {
        Some(x) => format!(".{x}"),
        None => String::new(),
    };

    match attempt {
        0 => format!("{handle}{extension}"),
        _ => format!("{handle} ({attempt}){extension}"),
    }
}

/// Writes the bytes `b` to file `f`, propagating any errors to the caller. If the write fails,
/// the buffer is never flushed.
async fn write_and_flush(mut f: File, b: &[u8]) -> std::io::Result<()> {
    // Write to the file.
    f.write_all(b).await?;
    // Flush the output before returning.
    f.flush().await
}

#[cfg(test)]
mod tests {
    use super::{candidate_file_name, get_file_extension};

    #[test]
    fn test_candidate_names() {
        let filename = "test";
        let ext: Option<&str> = Some("txt");
        let mut attempt: usize = 0;

        // Attempt 0, with extension.
        let mut cand = candidate_file_name(filename, ext, attempt);
        assert_eq!("test.txt", cand.as_str());

        // Attempt 3, with extension
        attempt = 3;

        cand = candidate_file_name(filename, ext, attempt);
        assert_eq!("test (3).txt", cand.as_str());

        // Attempt 0, with no extension.
        attempt = 0;

        cand = candidate_file_name(filename, None, attempt);
        assert_eq!("test", cand.as_str());

        // Attempt 10 with no extension.
        attempt = 10;

        cand = candidate_file_name(filename, None, attempt);
        assert_eq!("test (10)", cand.as_str());

        // Attempt 100 with extension.
        attempt = 100;

        cand = candidate_file_name(filename, ext, attempt);
        assert_eq!("test (100).txt", cand.as_str());
    }

    #[test]
    fn test_file_extension() {
        // Supported file types are parsed as Some(extension)
        let mut text = "image/webp";
        assert_eq!(Some("webp"), get_file_extension(text));

        text = "image/jpeg";
        assert_eq!(Some("jpeg"), get_file_extension(text));

        text = "image/png";
        assert_eq!(Some("png"), get_file_extension(text));

        // Unsupported filetypes are parsed as None.
        text = "image/???";
        assert_eq!(None, get_file_extension(text));

        // Video is parsed as None.
        text = "video/mp4";
        assert_eq!(None, get_file_extension(text));

        // Semicolons after the file name are ignored.
        text = "image/png; hello c:";
        assert_eq!(Some("png"), get_file_extension(text));
    }
}
