use reqwest::{Client, Response};

pub async fn write_image(cli: &Client, url: &str, filename: &str) -> Result<(), anyhow::Error> {
    let res = cli
    .get(url)
    .send()
    .await?
    .error_for_status()?;

    let extension = get_image_type(&res).ok_or_else(|| anyhow::anyhow!("No file extension"))?;

    dbg!(&res.headers().get("content-type"));

    dbg!(get_image_type(&res));

    let b = res.bytes().await?;

    let file = format!("{filename}.{extension}");

    tokio::fs::write(file, b).await?;

    Ok(())
}

fn get_image_type(res: &Response) -> Option<String> {
    match res.headers().get("content-type") {
        Some(txt) => {

            if let Some((_type, file)) = txt.to_str().ok()?.to_owned().rsplit_once("/") {
                Some(file.to_owned())
            } else {
                None
            }
        }
        None => None
    }
}