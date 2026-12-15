use crate::bluesky_post::Cursor;
use reqwest::{Client, Response};

/// A single request to app.bsky.feed.getAuthorFeed, with an author, limit, cursor (position) and
/// optional filter.
pub struct AuthorFeedRequest {
    actor: String,
    limit: u8,
    cursor: Option<Cursor>,
    filter: Option<String>,
}

impl AuthorFeedRequest {
    /// Default post limit for an author feed request
    pub const DEFAULT_LIMIT: u8 = 100;

    /// Constructs a new request with the given author, limit, cursor, and filter
    /// Fails if limit is greater than 100.
    pub fn build(
        actor: String,
        limit: u8,
        cursor: Option<Cursor>,
        filter: Option<String>,
    ) -> Option<Self> {
        match limit {
            101.. => None, // Bluesky doesn't allow limit > 100, so fail.
            _ => Some(Self {
                actor,
                limit,
                cursor,
                filter,
            }),
        }
    }

    /// Constructs a new request with the given actor and cursor. The request has no filter
    /// and a defautl limit of Self::DEFAULT_LIMIT.
    pub fn build_simple(actor: &str, cursor: Option<Cursor>) -> Self {
        let actor_owned = actor.to_owned(); // Turn unowwned values into owned ones.

        // Should always succeed.
        Self::build(actor_owned, Self::DEFAULT_LIMIT, cursor, None)
            .expect("Unreachable path when building an AuthorFeedRequest.")
    }

    /// Using the request and a &Client, makes a GET request to getAuthorFeed and returns the
    /// response.
    pub async fn get_author_feed(&self, cli: &Client) -> Result<Response, anyhow::Error> {
        // Get necessary parameters.
        let params = self.get_parameters();

        // Send request and await response.
        let res = cli
            .get("https://public.api.bsky.app/xrpc/app.bsky.feed.getAuthorFeed")
            .query(&params)
            .send()
            .await?;

        Ok(res)
    }

    /// Returns a Vec of the parameters for the GET request. If the Cursor or Filter are `None`, 
    /// the returned Vec does not include those.
    /// Todo: tests.
    fn get_parameters(&self) -> Vec<(&str, String)> {
        let mut params: Vec<(&str, String)> = Vec::new();

        let actor = self.actor.clone();
        params.push(("actor", actor));

        let limit = self.limit.to_string();
        params.push(("limit", limit));

        if let Some(c) = &self.cursor {
            params.push(("cursor", c.get().to_owned()));
        }

        if let Some(f) = self.filter.clone() {
            params.push(("filter", f));
        }

        params
    }
}
