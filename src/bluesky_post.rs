use crate::cid_list::CidList;
use crate::image_download::write_image;
use anyhow::anyhow;
use reqwest::{Client, Response};
use serde_json::Value;

/// Top-Level struct representing a Bluesky Post. It stores the post's URI, CID, author, and
/// text or embeds, if there are any. In the future, links to reposts/next post in the thread are
/// planned.
#[derive(Debug)]
#[allow(dead_code)]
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
#[allow(dead_code)]
pub struct Author {
    did: String,
    handle: String,
    display_name: Option<String>,
    pronouns: Option<String>,
}

/// Enum of all different post embed types currently supported. Currently, that only includes
/// images.
#[derive(Debug)]
pub enum Embed {
    Image(ImageData),
}

/// Struct to represent the data currently stored for an image in bluesky. Instead of storing
/// the raw bytes of the image, or a file, it stores a link to the image, which is on bluesky's
/// servers. That link can then be used to download the image. The struct also stores the alt text,
/// if there is any.
#[derive(Debug)]
pub struct ImageData {
    fullsize: String,
    alt_text: Option<String>,
}

#[derive(Debug)]
pub struct Cursor(pub String);

impl BlueskyPost {
    /// Using a Response object to getAuthorFeed, returns Ok(Vec<BlueskyPost>) if that Response
    /// can be parsed into posts. Returns an error if that is not possible, such as if the format
    /// is wrong or if required fields (like the author or CID) are missing.
    pub async fn get_posts(res: Response) -> Result<(Vec<Self>, Cursor), anyhow::Error> {
        let mut result: Vec<BlueskyPost> = Vec::new();

        let as_json: Value = res.json().await?;

        // Feed stores all the posts in the request (required).
        let feed = as_json
            .get("feed")
            .ok_or_else(|| anyhow!("No feed field in response."))?;

        let cursor = Cursor(get_required_text_field(&as_json, "cursor")?);

        // Current post.
        let mut current_index: usize = 0;

        // Loop over al posts in `feed`.
        while let Some(post) = feed.get(current_index).and_then(|x| x.get("post")) {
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
                .map(Embed::get_images)
                .unwrap_or(Ok(Vec::new()))?;

            let new_post = BlueskyPost {
                uri,
                cid,
                author,
                text,
                embeds: images,
            };

            result.push(new_post);

            current_index += 1;
        }

        Ok((result, cursor))
    }

    /// Returns a Vec of all the image embeds in this post, stored as ImageData. Returns an empty
    /// vector if there are no images in the post.
    fn get_images(&self) -> Vec<&ImageData> {
        let mut result: Vec<&ImageData> = Vec::new();

        for image in &self.embeds {
            match image {
                // Todo: add more match arms when more data types are supported.
                Embed::Image(data) => result.push(data),
            }
        }

        result
    }

    /// Stores all the images in this post onto disk. Automatically checks if the post has already
    /// been stored, and generates an automatic filename for the post (though some aspects of
    /// this are a work in progress).
    pub async fn store_images(&self, cli: &Client) -> Result<(), anyhow::Error> {
        let images = self.get_images();

        let add_counter = images.len() > 1;
        // Need to do this for counter because get_filename() expects an Option<usize>.
        let mut counter = { if add_counter { Some(0_usize) } else { None } };

        // CidList is a data structure that is always synced with a file, so the list of all
        // currently recorded posts is persistent.
        let mut cid_list = CidList::build();

        for image in images {
            // Only write the image if it is not currently contained in CidList.
            // Todo: Change this so that it is a guard instead of checking twice.
            // So check if it contains &self.cid once, and return early if true.
            if !cid_list.contains(&self.cid) {
                let filename = self.get_filename(image, counter);
                println!("Writing image with filename {filename}.");
                let written = write_image(cli, &image.fullsize, &filename).await?;
                println!("Wrote: {written}.")
            }

            // Only update the counter if it is Some(x).
            if let Some(x) = &mut counter {
                *x += 1;
            }
        }

        if !cid_list.contains(&self.cid) {
            cid_list.add(self.cid.to_owned())?;
        }

        Ok(())
    }

    /// Returns the filename (minus the extension) for a given &ImageData and an optional number
    /// suffix. If there is any ascii alphanumeric alt text, it is truncated to Embed::MAX_ALT_LEN 
    /// characters and used for the filename. If there is not, the post's CID is used instead. The 
    /// counter suffix is added at the end if needed. Currently does not check that the filename 
    /// is not taken, but this is planned for the future. Todo: Implement this and change the 
    /// filename if needed.
    fn get_filename(&self, image: &ImageData, counter: Option<usize>) -> String {
        let mut filename = String::from("images");

        if let Some(alt) = image.alt_text.as_deref().and_then(Embed::sanitize_alt_text) {
            
            filename = format!("{filename}/{alt}");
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
    /// Returns Ok(Author) if the `data` has did, handle, and optionally displayName and pronouns
    /// fields. For Bluesky, expects `data` to be the data in the `author` field. Errors if there
    /// is no "did" or "handle" field, since those are required.
    fn get_author(data: &Value) -> Result<Author, anyhow::Error> {
        // Get each component.
        // Todo: Add bio.
        let author_did = get_required_text_field(data, "did")?;

        let author_handle = get_required_text_field(data, "handle")?;

        let author_display_name = get_optional_text_field(data, "displayName");

        let author_pronouns = get_optional_text_field(data, "pronouns");

        // Wrap into struct.
        Ok(Author {
            did: author_did,
            handle: author_handle,
            display_name: author_display_name,
            pronouns: author_pronouns,
        })
    }
}

impl Embed {
    const MAX_ALT_LEN: usize = 60;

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

            let new_image = ImageData {
                alt_text: alt,
                fullsize,
            };

            images.push(new_image);

            image_index += 1;
        }

        // Map to Vec<Embed>.
        let embeds: Vec<Embed> = images.into_iter().map(Embed::Image).collect();

        Ok(embeds)
    }

    /// Returns the sanitized version of a string that is safe for filenames. If the alt text
    /// contains no (ascii) alphanumeric characters, returns None. Otherwise, returns a string with
    /// all non-ascii alphanumeric characters turned into '_', and truncated to Self::MAX_ALT_LEN 
    /// characters (default is 60). Sequences of invalid characters are replaced by only one 
    /// underscore, so "hi!! hello" becomes "hi_hello". Also truncates final invalid characters, 
    /// so "hi!!" becomes "hi". Turns all uppercase characters into lowercase, so 
    /// "Hi" becomes "hi". Leading invalid characters are also removed, so "!!hi" becomes "hi".
    fn sanitize_alt_text(alt: &str) -> Option<String> {
        let mut result = String::new();

        for c in alt.chars() {
            if c.is_ascii_alphanumeric() {
                // Push if the char is alphanumeric and ascii, and make it lowercase.
                result.push(c.to_ascii_lowercase());
            } else if !result.is_empty() && !result.ends_with('_') {
                // Only push an '_' if the previous character wasn't an underscore and the result
                // isn't empty.
                result.push('_');
            }

            if result.len() >= Self::MAX_ALT_LEN {
                break;
            }
        }

        // Truncate trailing '_'.
        result.truncate(result.trim_end_matches('_').len());

        // If empty, return None.
        if !result.is_empty() {
            Some(result)
        } else {
            None
        }
    }
}

/// Returns Ok(value) if the string field `fieldname` exists in `data`, otherwise propagates an
/// error, including if the field is not a string, is null, or is empty..
fn get_required_text_field(data: &Value, fieldname: &str) -> Result<String, anyhow::Error> {
    data.get(fieldname)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| anyhow!("No {fieldname} found or not a string."))
}

/// Returns Some(value) if the string field `fieldname` exists in `data`, otherwise None. Also
/// returns None if the field is the empty string, null, or the wrong type.
fn get_optional_text_field(data: &Value, fieldname: &str) -> Option<String> {
    data.get(fieldname)
        .and_then(Value::as_str)
        .filter(|x| !x.is_empty())
        .map(str::to_owned)
}
