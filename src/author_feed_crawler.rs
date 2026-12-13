use crate::author_feed::AuthorFeedRequest;
use crate::bluesky_post::{BlueskyPost, Cursor};
use crate::cid_list::CidList;
use reqwest::{Client, Response};

pub struct AuthorFeedCrawler {
    author: String,
    cursor: Option<Cursor>,
    client: Client,
    cid_list: CidList,
}

impl AuthorFeedCrawler {
    /// Creates a new AuthorFeedCrawler instance. Expects `handle` to be a valid Bluesky handle.
    pub fn new(handle: &str) -> Result<Self, anyhow::Error> {
        Ok(Self {
            author: handle.to_owned(),
            cursor: Some(Cursor(String::new())),
            client: Client::new(),
            cid_list: CidList::build_default()?,
        })
    }

    /// Gets a response from the Bluesky servers.
    async fn get_response(&self) -> Result<Response, anyhow::Error> {
        let res = AuthorFeedRequest::build_simple(&self.author, self.cursor.clone().map(|x| x.0));

        res.get_author_feed(&self.client).await
    }

    /// Gets a Vec<BlueskyPost> from a Response.
    async fn get_posts(
        &self,
        res: Response,
    ) -> Result<(Vec<BlueskyPost>, Option<Cursor>), anyhow::Error> {
        BlueskyPost::get_posts(res).await
    }

    /// Saves all the embeds in a Vec<&BlueskyPost>.
    async fn save_embeds(&mut self, posts: Vec<&BlueskyPost>) -> Result<(), anyhow::Error> {
        for post in &posts {
            post.store_images(&self.client, &mut self.cid_list).await?;
        }

        Ok(())
    }

    /// Replaces the current cursor with `cursor`.
    fn update_cursor(&mut self, cursor: Option<Cursor>) {
        self.cursor = cursor;
    }

    /// If the cursor is not `None`, makes a request, parses it into posts, updates the cursor, and 
    /// saves the embeds from the posts.
    pub async fn crawl(&mut self) -> Result<bool, anyhow::Error> {
        if self.cursor.is_none() {
            return Ok(false);
        }

        println!("Requesting.");
        let res = self.get_response().await?;
        println!("Got response.");

        let (posts, cursor) = self.get_posts(res).await?;

        self.update_cursor(cursor);
        self.save_embeds(posts.iter().collect()).await?;

        Ok(true)
    }
}
