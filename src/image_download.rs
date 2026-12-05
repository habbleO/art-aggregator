use reqwest::{Client, Response, header::HeaderMap};
use bytes::Bytes;
use std::io::ErrorKind;
use tokio::fs::OpenOptions;
use tokio::io::AsyncWriteExt;
use anyhow::anyhow;

pub const MAX_FILE_NAME_ATTEMPTS: usize = 1000;

/// Writes the image at `url` to a file with `filename`. Uses the GET request headers to
/// determine the file extension. Returns the name of the written file. If there is some IO error, 
/// or writing fails after MAX_FILE_NAME_ATTEMPTS writes, then an error is propagated.
pub async fn write_image(cli: &Client, url: &str, filename: &str) -> Result<String, anyhow::Error> {
    // Get the response from the url.
    let res = cli.get(url).send().await?;

    let (b, extension) = fetch_image_data(res).await?;

    for attempt in 0..MAX_FILE_NAME_ATTEMPTS {
        let file = candidate_file_name(filename, extension, attempt);

        // Create a new file if it doesn't exist, or error if it does.
        let result = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&file)
            .await;

        // If the file opens okay, put it into `handle`. Otherwise, propagate the error.
        let mut handle = match result {
            Ok(f) => f,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        };

        // Write to the file.
        handle.write_all(&b).await?;
        // Flush the output before returning.
        handle.flush().await?;

        return Ok(file);
    }

    Err(anyhow!(format!("Failed to write file after {MAX_FILE_NAME_ATTEMPTS} attempts.")))
}

/// Uses a Response's HeaderMap to determine the extension of it's file. Does not add the leading 
/// ".".
fn extension_from_headers(heads: &HeaderMap) -> Option<&'static str> {
    heads.get(reqwest::header::CONTENT_TYPE)
    .and_then(|v| v.to_str().ok())
    .and_then(get_file_extension)
}

/// Returns the file extension contained in the "content-type" header. Expects the header to
/// contain: [something]/[extension], which is used by Bluesky. Also can parse that followed by a
/// semicolon and other data.
fn get_file_extension(txt: &str) -> Option<&'static str> {
    let extension = txt.split(';')
                            .next()
                            .unwrap_or("")
                            .trim()
                            .to_ascii_lowercase();
    
    match extension.as_str() {
        "image/jpeg" => Some("jpeg"),
        "image/png"  => Some("png"),
        "image/webp" => Some("webp"),
        _            => None
    }

}

/// If the Response in `res` does not have an error status, and the body can be converted into
/// bytes, returns Ok(Body, Some(File Extension)) if no file extension is found, that item is None.
/// Errors if the response has an Error status, or it's bytes cannot be accessed.
async fn fetch_image_data(res: Response) -> Result<(Bytes, Option<&'static str>), anyhow::Error> {
    let res = res.error_for_status()?;

    // Find the extension.
    let extension = extension_from_headers(&res.headers());

    let b = res.bytes().await?;

    Ok((b, extension))
}

/// Returns a candidate file name with a given handle. If `ext` is none, the file will have no 
/// listed extension. If attempt is 0, then the file will not have anything added to it. Otherwise, 
/// the file has (attempt) added before the extension. So a maximal filename will look like: 
/// [handle] ([attempt]).[extension].
fn candidate_file_name(handle: &str, ext: Option<&str>, attempt: usize) -> String {
    let extension = match ext {
        Some(x) => format!(".{x}"),
        None => String::new()
    };

    match attempt {
        0 => format!("{handle}{extension}"),
        _ => format!("{handle} ({attempt:02}){extension}")
    }
}