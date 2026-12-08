use crate::cid_list::CidList;
use crate::image_download::write_image;
use reqwest::{Client, Response};

use crate::author_feed_response::{AuthorView, BlueskyResponse, ImageView, PostView};

/// Top-Level struct representing a Bluesky Post. It stores the post's URI, CID, author, and
/// text or embeds, if there are any. In the future, links to reposts/next post in the thread are
/// planned.
#[derive(Debug, PartialEq)]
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
#[derive(Debug, PartialEq)]
#[allow(dead_code)]
pub struct Author {
    did: String,
    handle: String,
    display_name: Option<String>,
    pronouns: Option<String>,
}

/// Enum of all different post embed types currently supported. Currently, that only includes
/// images.
#[derive(Debug, PartialEq)]
pub enum Embed {
    Image(ImageData),
}

/// Struct to represent the data currently stored for an image in bluesky. Instead of storing
/// the raw bytes of the image, or a file, it stores a link to the image, which is on bluesky's
/// servers. That link can then be used to download the image. The struct also stores the alt text,
/// if there is any.
#[derive(Debug, PartialEq)]
pub struct ImageData {
    fullsize: String,
    alt_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cursor(pub String);

#[allow(dead_code)]
impl BlueskyPost {
    /// Tries to parse a Response into a Vec<BlueskyPost> and Option<Cursor>. Consumes the
    /// Response. May error if required fields are missing or getting the text from the Response
    /// fails.
    pub async fn get_posts(res: Response) -> Result<(Vec<Self>, Option<Cursor>), anyhow::Error> {
        Self::parse_response_text(&BlueskyResponse::fetch_response(res).await?)
    }

    /// Tries to parse the text from a Response into a Vec<BlueskyPost> and Option<Cursor>. May
    /// fail if required fields are missing.
    pub fn parse_response_text(text: &str) -> Result<(Vec<Self>, Option<Cursor>), anyhow::Error> {
        // Result Vec of posts. Todo: Use an iterator over bsky_response.feed.
        let mut result: Vec<BlueskyPost> = Vec::new();

        let bsky_response = BlueskyResponse::build(text)?;

        let cursor = bsky_response.cursor.map(Cursor);

        // bsky_response.feed is an array of FeedViewPosts.
        for feed_view_post in bsky_response.feed {
            let post = feed_view_post.post;

            result.push(BlueskyPost::from(post));
        }

        Ok((result, cursor))
    }

    /// Returns a Vec of all the image embeds in this post, stored as ImageData. Returns an empty
    /// vector if there are no images in the post.
    pub fn get_images(&self) -> Vec<&ImageData> {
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
    pub async fn store_images(
        &self,
        cli: &Client,
        cid_list: &mut CidList,
    ) -> Result<(), anyhow::Error> {
        let images = self.get_images();

        let add_counter = images.len() > 1;
        // Need to do this for counter because get_filename() expects an Option<usize>.
        let mut counter = { if add_counter { Some(0_usize) } else { None } };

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
    /// counter suffix is added at the end if needed. Does not check that the filename is not
    /// taken.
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

    pub fn uri(&self) -> &str {
        &self.uri
    }

    pub fn cid(&self) -> &str {
        &self.cid
    }

    pub fn author(&self) -> &Author {
        &self.author
    }

    pub fn text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    pub fn embeds(&self) -> Vec<&Embed> {
        self.embeds.iter().collect()
    }
}

#[allow(dead_code)]
impl Author {
    pub fn did(&self) -> &str {
        &self.did
    }

    pub fn handle(&self) -> &str {
        &self.handle
    }

    pub fn display_name(&self) -> Option<&str> {
        self.display_name.as_deref()
    }

    pub fn pronouns(&self) -> Option<&str> {
        self.pronouns.as_deref()
    }
}

impl Embed {
    const MAX_ALT_LEN: usize = 60;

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

#[allow(dead_code)]
impl ImageData {
    pub fn alt_text(&self) -> Option<&str> {
        self.alt_text.as_deref()
    }

    pub fn fullsize(&self) -> &str {
        &self.fullsize
    }
}

/// Helper trait implementation to turn Bluesky's author data into an Author.
impl From<AuthorView> for Author {
    fn from(value: AuthorView) -> Self {
        // Todo: make this match statement a helper function on its own.
        let display_name = match value.display_name {
            Some(c) if c.trim().is_empty() => None,
            Some(c) => Some(c),
            None => None,
        };

        let pronouns = match value.pronouns {
            Some(c) if c.trim().is_empty() => None,
            Some(c) => Some(c),
            None => None,
        };

        Self {
            did: value.did,
            handle: value.handle,
            display_name,
            pronouns,
        }
    }
}

/// Helper trait implementation to turn Bluesky's response into an ImageData.
impl From<ImageView> for ImageData {
    fn from(value: ImageView) -> Self {
        let alt_text = match value.alt {
            Some(c) if c.trim().is_empty() => None,
            Some(c) => Some(c),
            None => None,
        };

        Self {
            alt_text,
            fullsize: value.fullsize,
        }
    }
}

/// Helper trait implementation to parse part of the .json that Bluesky sends into a BlueskyPost.
impl From<PostView> for BlueskyPost {
    fn from(value: PostView) -> Self {
        // Post uri (required).
        let uri = value.uri;
        // Post cid (required).
        let cid = value.cid;

        // Post author (required, handled in From<AuthorView> impl).
        let author = Author::from(value.author);

        // Post text. If there is no text, Bluesky sends an empty string, so that needs to be
        // handled as None, as shown below. Could probably do this with if/let but this is
        // cleaner I think.
        let text = match value.record.and_then(|x| x.text) {
            Some(c) if c.trim().is_empty() => None,
            Some(c) => Some(c),
            None => None,
        };

        // Post embeds (contains images, videos, etc.)
        let embed_view = value.embed;

        let image_embeds: Vec<Embed>;

        // Get the images from the embed_view.
        if let Some(image_views) = embed_view.and_then(|x| x.images) {
            let mut images: Vec<ImageData> = Vec::new();

            for image_view in image_views {
                images.push(ImageData::from(image_view));
            }

            // Map from ImageData to Embed::Image(ImageData).
            image_embeds = images.into_iter().map(Embed::Image).collect();
        } else {
            // If no image_embed, push an empty Vec.
            image_embeds = Vec::new();
        }

        BlueskyPost {
            uri,
            cid,
            author,
            text,
            embeds: image_embeds,
        }
    }
}
