mod json;
mod image_download;

#[allow(unused)]
mod bluesky_post;

use reqwest::{Client, Response};

pub const CIDS_FILE: &str = "cids.json";

/// A single request to app.bsky.feed.getAuthorFeed, with an author, limit, cursor (position) and
/// optional filter.
pub struct AuthorFeedRequest {
    actor: String,
    limit: u8,
    cursor: String,
    filter: Option<String>
}

impl AuthorFeedRequest {
    /// Default post limit for an author feed request
    pub const DEFAULT_LIMIT: u8 = 15;

    /// Constructs a new request with the given author, limit, cursor, and filter
    /// Fails if limit is greater than 100.
    pub fn build(actor: String, limit: u8, cursor: String, filter: Option<String>) -> Option<Self> {
        match limit {
            101.. => None, // Bluesky doesn't allow limit > 100, so fail.
            _ => Some(Self {actor, limit, cursor, filter})
        }
    }

    /// Constructs a new request with the given actor and cursor. The request has no filter
    /// and a defautl limit of Self::DEFAULT_LIMIT.
    pub fn build_simple(actor: &str, cursor: Option<String>) -> Self {
        let actor_owned = actor.to_owned(); // Turn unowwned values into owned ones.
        let cursor_owned = match cursor {
            Some(c) => c,
            None => String::from("")
        };

        // Should always succeed.
        Self::build(
            actor_owned, 
            Self::DEFAULT_LIMIT, 
            cursor_owned, 
            None).expect("????")
    }

    /// Using the request and a &Client, makes a GET request to getAuthorFeed and returns the 
    /// response.
    pub async fn get_author_feed(&self, cli: &Client) -> Result<Response, anyhow::Error> {
        // Get necessary parameters
        let actor = self.actor.as_str();
        let limit_owned = self.limit.to_string();
        let cursor = self.cursor.as_str();
        let filter = match &self.filter {
            Some(f) => f.to_owned(),
            None => String::from("")
        };

        // Send request and await response.
        let res = cli
        .get("https://public.api.bsky.app/xrpc/app.bsky.feed.getAuthorFeed")
        .query(&[("actor", actor), ("limit", &limit_owned), ("cursor", cursor), ("filter", &filter)])
        .send().await?;

        return Ok(res);
    }
}

fn setup() {
    // Todo: add use for this. Check if a path already exists before overwriting it.
    let _ = std::fs::File::create_new(CIDS_FILE);
}


#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {

    setup(); // Currently unused.
    
    let cli = Client::new();

    let res = AuthorFeedRequest::build_simple("nthcircle.bsky.social", None);

    let response = res.get_author_feed(&cli).await?;
    println!("Got response");

    let posts = bluesky_post::BlueskyPost::get_posts(response).await?;

    for post in &posts {
        post.store_images(&cli).await?;
    }

    println!("{}", posts.len());

    Ok(())
}
