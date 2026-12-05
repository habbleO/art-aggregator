use reqwest::{Response, Client};
use serde_json::Value;
use anyhow::anyhow;
use crate::image_download::write_image;
use crate::cid_list::CidList;

/// Top-Level struct representing a Bluesky Post. It stores the post's URI, CID, author, and
/// text or embeds, if there are any. In the future, links to reposts/next post in the thread are
/// planned.
#[derive(Debug)]
pub struct BlueskyPost {
    uri: String,
    cid: String,
    author: Author,
    text: Option<String>,
    embeds: Vec<Embed>,
}

/// Post containing a Bluesky user's data. Currently stores the DID (unique identifier), handle,
/// display name, and pronouns, if they have been set.
#[derive(Debug)]
pub struct Author {
    did: String,
    handle: String,
    display_name: String,
    pronouns: Option<String>
}

/// Enum of all different post embed types currently supported. Currently, that only includes
/// images.
#[derive(Debug)]
pub enum Embed {
    Image(ImageData)
}

/// Struct to represent the data currently stored for an image in bluesky. Instead of storing
/// the raw bytes of the image, or a file, it stores a link to the image, which is on bluesky's
/// servers. That link can then be used to download the image. The struct also stores the alt text, 
/// if there is any.
#[derive(Debug)]
pub struct ImageData {
    fullsize: String,
    alt_text: Option<String>
}

impl BlueskyPost {
    /// Using a Response object to getAuthorFeed, returns Ok(Vec<BlueskyPost>) if that Response 
    /// can be parsed into posts. Returns an error if that is not possible, such as if the format
    /// is wrong or if required fields (like the author or CID) are missing.
    pub async fn get_posts(res: Response) -> Result<Vec<Self>, anyhow::Error> {
        let mut result: Vec<BlueskyPost> = Vec::new();

        let as_json: Value = res.json().await?;

        // Feed stores all the posts in the request (required).
        let feed = as_json
            .get("feed")
            .ok_or_else(|| anyhow!("No feed field in response."))?;

        // Current post.
        let mut current_index: usize = 0;

        // Loop over al posts in `feed`.
        while let Some(post) = feed.get(current_index)
            .and_then(|x| x.get("post")) {

            let uri = get_required_text_field(post, "uri")?;
            
            let cid: String = get_required_text_field(post, "cid")?;

            // Todo: Make a Value -> Value function for parsing required fields. It should probably 
            // be able to use .and_then() to parse multiple fields at once.
            let author_data = post
                .get("author")
                .ok_or_else(|| anyhow!("No author found."))?;

            let author = Author::get_author(author_data)?;

            let text: Option<String>;

            if let Some(rec) = post.get("record") {
                text = get_optional_text_field(rec, "text");
            } else {
                text = None;
            }
            
            // Option<Array of Images>
            let images = post
                .get("embed")
                .and_then(|x| x.get("images"))
                .map(|x| Embed::get_images(x))
                .unwrap_or(Ok(Vec::new()))?;

            let new_post = BlueskyPost {
                uri, cid, author, text, embeds: images
            };

            result.push(new_post);

            current_index += 1;
        }
        
        return Ok(result);
    }

    /// Returns a Vec of all the image embeds in this post, stored as ImageData. Returns an empty 
    /// vector if there are no images in the post.
    fn get_images(&self) -> Vec<&ImageData> {
        let mut result: Vec<&ImageData> = Vec::new();

        for image in &self.embeds {
            match image { // Todo: add more match arms when more data types are supported.
                Embed::Image(data) => result.push(data),
            }
        }

        return result;
    }

    /// Stores all the images in this post onto disk. Automatically checks if the post has already 
    /// been stored, and generates an automatic filename for the post (though some aspects of 
    /// this are a work in progress).
    pub async fn store_images(&self, cli: &Client) -> Result<(), anyhow::Error>{
        let images = self.get_images();

        let add_counter = images.len() > 1;
        // Need to do this for counter because get_filename() expects an Option<usize>.
        let mut counter = {
            if add_counter {
                Some(0 as usize)
            } else {
                None
            }
        };

        // CidList is a data structure that is always synced with a file, so the list of all 
        // currently recorded posts is persistent.
        let mut cid_list = CidList::build();

        for image in images {
            // Only write the image if it is not currently contained in CidList.
            // Todo: Change this so that it is a guard instead of checking twice.
            // So check if it contains &self.cid once, and return early if true.
            if !cid_list.contains(&self.cid) {
                let filename = self.get_filename(image, counter);
                write_image(cli, &image.fullsize, &filename).await?;
            }

            // Only update the counter if it is Some(x).
            if let Some(x) = &mut counter {
                *x += 1;
            }
        }

        if !cid_list.contains(&self.cid) {
            cid_list.add(self.cid.to_owned());
        }

        Ok(())
    }

    /// Returns the filename (minus the extension) for a given &ImageData and an optional number 
    /// suffix. If there is any alt text, that is used in the filename, truncated to 60 characters. 
    /// If there is not, the post's CID is used instead. The counter suffix is added at the end if 
    /// needed. Currently does not check that the filename is not taken, but this is planned for 
    /// the future. Todo: Implement this and change the filename if needed.
    fn get_filename(&self, image: &ImageData, counter: Option<usize>) -> String {
        let mut filename = String::from("images");

        if let Some(alt) = &image.alt_text {
            filename = format!("{filename}/{:.60}", alt);
        } else {
            filename = format!("{filename}/{}", self.cid);
        }

        if let Some(x) = counter {
            filename = format!("{}_{:02}", filename, x);
        }   

        filename
    }

}

impl Author {
    /// Returns Some(Author) if the `data` has did, handle, displayName, and optionally pronouns
    /// fields. For Bluesky, expects `data` to be the data in the `author` field.
    fn get_author(data: &Value) -> Result<Author, anyhow::Error> {
        // Get each component.
        // Todo: Add bio.
        let author_did = get_required_text_field(data, "did")?;

        let author_handle = get_required_text_field(data, "handle")?;

        let author_display_name = get_required_text_field(data, "displayName")?;

        let author_pronouns = get_optional_text_field(data, "pronouns");

        // Wrap into struct.
        Ok(Author {
            did: author_did, 
            handle: author_handle, 
            display_name: author_display_name, 
            pronouns: author_pronouns})
    }
}

impl Embed {
    /// Returns a Vec<Embed::Image> from Bluesky json data. Requires an array of elements with
    /// "alt" and "fullsize" fields.
    fn get_images(data: &Value) -> Result<Vec<Embed>, anyhow::Error> {
        let mut images: Vec<ImageData> = Vec::new();

        let mut image_index = 0; // Current image in the post.

        // While `data` still has the field `image_index`. ~Loop over all images.
        while let Some(image) = data.get(image_index) {
            // Get fields and add to vector.
            let fullsize = get_required_text_field(image, "fullsize")?;

            let alt = get_optional_text_field(image, "alt");

            let new_image = ImageData {alt_text: alt, fullsize};

            images.push(new_image);

            image_index += 1;
        }

        // Map to Vec<Embed>.
        let embeds: Vec<Embed> = images.into_iter().map(|x| Embed::Image(x)).collect();

        return Ok(embeds);
    }
}

/// Returns Ok(value) if the field `fieldname` exists in `data`, otherwise propagates an error.
fn get_required_text_field(data: &Value, fieldname: &str) -> Result<String, anyhow::Error> {
    Ok(data
        .get(fieldname)
        .ok_or_else(|| anyhow!("No {fieldname} found."))? // Error out if not found.
        .to_string() // Get string from field value.
        .trim_prefix("\"") // Strip starting and ending quotes.
        .trim_suffix("\"")
        .to_owned())
}

/// Returns Some(value) if the field `fieldname` exists in `data`, otherwise None. Todo: needs 
/// to also work if the field is absent entirely.
fn get_optional_text_field(data: &Value, fieldname: &str) -> Option<String> {
    let field = data
        .get(fieldname)
        .map(|x| x.to_string()
            .trim_prefix("\"")
            .trim_suffix("\"")
            .to_owned())?;

    if field.is_empty() { // Return none if the field is the empty string.
        return None;
    } else {
        return Some(field);
    }
}