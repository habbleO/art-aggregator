use reqwest::{Client, Response};

/// Writes the image at `url` to a file with `filename`. Uses the GET request headers to 
/// determine the file extension.
pub async fn write_image(cli: &Client, url: &str, filename: &str) -> Result<(), anyhow::Error> {
    // Get the response from the url.
    let res = cli
    .get(url)
    .send()
    .await?
    .error_for_status()?;

    // Find the extension, and error out if it is not found.
    let extension = get_content_type(&res)
    .ok_or_else(|| anyhow::anyhow!("No file extension"))?;

    let b = res.bytes().await?;
    let file = format!("{filename}.{extension}");

    println!("Writing image with filename: {}", &filename);
    // Write the data to a file.
    tokio::fs::write(file, b).await?;

    Ok(())
}

/// Returns the file extension contained in the "content-type" header. Expects the header to
/// contain: [something]/[extension], which is used by Bluesky.
fn get_content_type(res: &Response) -> Option<String> {
    match res.headers().get("content-type") {
        Some(txt) => {

            // Split on the `/` character and return the right of it.
            if let Some((_type, file)) = txt.to_str().ok()?.to_owned()
            .rsplit_once("/") {
                Some(file.to_owned())
            } else {
                None
            }
        }
        None => None
    }
}