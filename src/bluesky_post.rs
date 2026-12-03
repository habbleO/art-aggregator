use reqwest::{Response};
use serde_json::Value;

#[derive(Debug)]
pub struct BlueskyPost {
    uri: String,
    cid: String,
    author: Author,
    text: Option<String>,
    embeds: Vec<Embed>,
}

#[derive(Debug)]
pub struct Author {
    did: String,
    handle: String,
    display_name: String,
    pronouns: Option<String>
}

#[derive(Debug)]
pub enum Embed {
    Image(ImageData)
}


#[derive(Debug)]
pub struct ImageData {
    fullsize: String,
    alt_text: String
}

pub async fn get_posts(res: Response) -> Result<Vec<BlueskyPost>, anyhow::Error> {
    let mut result: Vec<BlueskyPost> = Vec::new();

    let as_json: Value = res.json().await?;

    let feed = as_json.get("feed").ok_or_else(|| anyhow::anyhow!("??"))?;

    let mut current_index: usize = 0;

    while let Some(post) = feed.get(current_index)
        .and_then(|x| x.get("post")) {
        let uri = post.get("uri").unwrap().to_string();
        let cid: String = post.get("cid").unwrap().to_string();

        let author_data = post.get("author").unwrap();

        let author = get_author(author_data).unwrap();

        let text = post
            .get("record")
            .and_then(|x| x.get("text"))
            .map(|x| x.to_string());
        
        // Option<Array of Images>
        let images = post
            .get("embed")
            .and_then(|x| x.get("images"))
            .map(|x| get_images(x))
            .unwrap_or(Vec::new());

        let new_post = BlueskyPost {
            uri, cid, author, text, embeds: images
        };

        result.push(new_post);

        current_index += 1;
    }
    

    return Ok(result);
}

/// Returns Some(Author) if the `data` has did, handle, displayName, and optionally pronouns
/// fields. For Bluesky, expects `data` to be the data in the `author` field.
fn get_author(data: &Value) -> Option<Author> {
    let author_did = data
        .get("did").unwrap().to_string();

    let author_handle = data
        .get("handle").unwrap().to_string();

    let author_display_name = data
        .get("displayName").unwrap().to_string();

    let author_pronouns = data
        .get("pronouns")
        .map(|x| x.to_string());

    Some(Author {
        did: author_did, 
        handle: author_handle, 
        display_name: author_display_name, 
        pronouns: author_pronouns})
}

fn get_images(data: &Value) -> Vec<Embed> {
    let mut images: Vec<ImageData> = Vec::new();

    let mut image_index = 0;

    while let Some(image) = data.get(image_index) {

        let alt = image.get("alt").unwrap().to_string();
        let fullsize = image.get("fullsize").unwrap().to_string();

        let new_image = ImageData {alt_text: alt, fullsize};

        images.push(new_image);

        image_index += 1;
    }

    let embeds: Vec<Embed> = images.into_iter().map(|x| Embed::Image(x)).collect();

    return embeds;
}