use crate::cid_list::CidList;
use crate::image_download::write_image;
use reqwest::{Client, Response};
use tracing::info;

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
    reply_uri: Option<String>,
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
        // Get response.
        let bsky_response = BlueskyResponse::build(text)?;

        let cursor = bsky_response.cursor.map(Cursor);

        // Iterator to map the response to a Vec<BlueskyPost> using the From<PostView>
        // implementation for BlueskyPost.
        let result: Vec<BlueskyPost> = bsky_response
            .feed
            .into_iter()
            .map(|x| BlueskyPost::from(x.post))
            .collect();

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
            if cid_list.contains(&self.cid) {
                return Ok(());
            }

            let filename = self.get_filename(image, counter);
            info!("Writing image with filename {filename}.");
            let written = write_image(cli, &image.fullsize, &filename).await?;
            info!("Wrote: {written}.");

            // Only update the counter if it is Some(x).
            if let Some(x) = &mut counter {
                *x += 1;
            }
        }

        cid_list.add(self.cid.to_owned())?;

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

    pub fn reply_uri(&self) -> Option<&str> {
        self.reply_uri.as_deref()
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

    fn get_image_embeds(embeds: Vec<ImageView>) -> Vec<Embed> {
        let mut images: Vec<ImageData> = Vec::new();

        for image_view in embeds {
            images.push(ImageData::from(image_view));
        }

        // Map from ImageData to Embed::Image(ImageData).
        images.into_iter().map(Embed::Image).collect()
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
        let mut image_embeds: Vec<Embed> = Vec::new();
        let mut reply_uri: Option<String> = None;

        // Todo: clean this up later and write tests for the new parts (check replies, putting
        // media in a post with a reply, etc.).
        if let Some(embeds) = embed_view {
            // Doing things in order like this is necessary to not need .clone() calls.
            let images_view = embeds.images;

            image_embeds = images_view
                .map(Embed::get_image_embeds)
                .unwrap_or_default();

            let media_images_view = embeds.media.and_then(|x| x.images);

            let media_embeds = media_images_view
                .map(Embed::get_image_embeds)
                .unwrap_or_default();

            reply_uri = embeds
                .record
                .and_then(|x| x.record)
                .map(|x| x.uri);

            image_embeds.extend(media_embeds);
        }

        BlueskyPost {
            uri,
            cid,
            author,
            text,
            embeds: image_embeds,
            reply_uri
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::bluesky_post::Embed;

    use super::{BlueskyPost, Cursor};

    const SAMPLE_RESPONSE: &str = include_str!("test_resources/pretty_author_feed_response.json");

    #[test]
    fn test_response_images() {
        let (posts, _) =
            BlueskyPost::parse_response_text(SAMPLE_RESPONSE).expect("Could not parse response.");

        // The five posts in the response.
        let first_post = &posts[0];
        let second_post = &posts[1];
        let third_post = &posts[2];
        let fourth_post = &posts[3];
        let fifth_post = &posts[4];

        // Check images.

        // The first post has two images.
        let first_post_images = first_post.get_images();
        assert_eq!(2, first_post_images.len());

        // The first post has no alt text.
        assert!(first_post_images[0].alt_text().is_none());
        assert!(first_post_images[1].alt_text().is_none());

        // The first post's image fullsize fields should not be empty.
        // Todo: Add a regex to check that the fullsize fields are a valid url.
        assert!(!first_post_images[0].fullsize().is_empty());
        assert!(!first_post_images[1].fullsize().is_empty());

        // The second post has zero images (but one video).
        let second_post_images = second_post.get_images();
        assert_eq!(0, second_post_images.len());

        // The third post has one image.
        let third_post_images = third_post.get_images();
        assert_eq!(1, third_post_images.len());

        // The third post has no alt text.
        assert!(third_post_images[0].alt_text().is_none());

        // The third post's image fullsize field should not be empty.
        assert!(!third_post_images[0].fullsize().is_empty());

        // The fourth post has one image.
        let fourth_post_images = fourth_post.get_images();
        assert_eq!(1, fourth_post_images.len());

        // The fourth post has alt text.
        assert!(fourth_post_images[0].alt_text().is_some());

        // The fourth post's image fullsize field should not be empty.
        assert!(!fourth_post_images[0].fullsize().is_empty());

        // The fifth post has one image.
        let fifth_post_images = fifth_post.get_images();
        assert_eq!(1, fifth_post_images.len());

        // The fifth post has no alt text.
        assert!(fifth_post_images[0].alt_text().is_none());

        // The fifth post's image fullsize field should not be empty.
        assert!(!fifth_post_images[0].fullsize().is_empty());
    }

    #[test]
    fn test_response_cursor() {
        let (_, cursor) =
            BlueskyPost::parse_response_text(SAMPLE_RESPONSE).expect("Could not parse response.");

        // Check the cursor is correct.
        assert!(cursor.is_some());
        assert_eq!(
            Some(Cursor(String::from("2026-12-04T01:18:04.185Z"))),
            cursor
        );
    }

    #[test]
    fn test_response_post_length() {
        let (posts, _) =
            BlueskyPost::parse_response_text(SAMPLE_RESPONSE).expect("Could not parse response.");

        // Check that each post is parsed.
        assert_eq!(5, posts.len());
    }

    #[test]
    fn test_response_text() {
        let (posts, _) =
            BlueskyPost::parse_response_text(SAMPLE_RESPONSE).expect("Could not parse response.");

        // Check text. Todo: check that the text is also correct and matches the post.

        assert!(posts[0].text().is_some());
        assert!(posts[1].text().is_some());
        assert!(posts[2].text().is_some());
        assert!(posts[3].text().is_some());
        assert!(posts[4].text().is_none());
    }

    #[test]
    fn test_response_reply_uri() {
        let (posts, _) =
            BlueskyPost::parse_response_text(SAMPLE_RESPONSE).expect("Could not parse response.");

        assert!(posts[0].reply_uri().is_none());
        assert!(posts[1].reply_uri().is_none());
        assert!(posts[2].reply_uri().is_none());
        assert!(posts[3].reply_uri().is_none());
        assert!(posts[4].reply_uri().is_none());
    }

    #[test]
    fn test_sanitize_alt_text_leading_invalid() {
        let invalid_texts = vec![
            "!?//!''\"hello", // leading non alphanumeric, ascii chars
            "вітаюhello",     // leading non-ascii chars
            "少女hello",      // leading non-ascii chars
            "üüühello",       // leading non-ascii chars
            " hello",         // single space
            "   hello",       // multiple spaces
            "\t\thello",      // multiple tabs
            "\n\nhello",      // newlines
        ];

        for alt in invalid_texts {
            assert_eq!(
                Some(String::from("hello")),
                Embed::sanitize_alt_text(alt),
                "{alt}"
            );
        }
    }

    #[test]
    fn test_sanitize_alt_text_trailing_invalid() {
        let invalid_texts = vec![
            "hello!?//!''\"", // leading non alphanumeric, ascii chars
            "helloвітаю",     // leading non-ascii chars
            "hello少女",      // leading non-ascii chars
            "helloüüü",       // leading non-ascii chars
            "hello_",         // single space
            "hello   ",       // multiple spaces
            "hello\t\t",      // multiple tabs
            "hello\n\n",      // newlines
        ];

        for alt in invalid_texts {
            assert_eq!(
                Some(String::from("hello")),
                Embed::sanitize_alt_text(alt),
                "{alt}"
            );
        }
    }

    #[test]
    fn test_sanitize_alt_text_medial_invalid() {
        let invalid_texts = vec![
            "hello\"hi",        // leading non alphanumeric, ascii chars
            "hello!?//!''\"hi", // leading non alphanumeric, ascii chars
            "helloвітаюhi",     // leading non-ascii chars
            "hello少女hi",      // leading non-ascii chars
            "helloüüühi",       // leading non-ascii chars
            "hello_hi",         // single space
            "hello   hi",       // multiple spaces
            "hello\t\thi",      // multiple tabs
            "hello\n\nhi",      // newlines
        ];

        for alt in invalid_texts {
            assert_eq!(
                Some(String::from("hello_hi")),
                Embed::sanitize_alt_text(alt),
                "{alt}"
            );
        }
    }

    #[test]
    fn test_invalid_alt_text() {
        let invalid_texts = vec![
            "!?//!''\"", // leading non alphanumeric, ascii chars
            "вітаю",     // leading non-ascii chars
            "少女",      // leading non-ascii chars
            "üüü",       // leading non-ascii chars
            "_",         // single space
            "   ",       // multiple spaces
            "\t\t",      // multiple tabs
            "\n\n",      // newlines
        ];

        for alt in invalid_texts {
            assert_eq!(None, Embed::sanitize_alt_text(alt), "{alt}");
        }
    }

    #[test]
    fn test_long_alt_text() {
        let invalid_texts = vec![
            // >60
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ];

        for alt in invalid_texts {
            assert_eq!(
                Some(String::from(
                    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" // 60
                )),
                Embed::sanitize_alt_text(alt),
                "{alt}"
            );
        }
    }
}
