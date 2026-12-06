use reqwest::{Client, Response};
use crate::author_feed::AuthorFeedRequest;
use crate::bluesky_post::{BlueskyPost, Cursor};

pub struct AuthorFeedCrawler {
    author: String,
    cursor: Cursor,
    client: Client,
}

impl AuthorFeedCrawler {
    pub fn new(handle: &str) -> Self {
        Self {
            author: handle.to_owned(), 
            cursor: Cursor(String::new()), 
            client: Client::new()}
    }

    async fn get_response(&self) -> Result<Response, anyhow::Error> {
        let res = AuthorFeedRequest::build_simple(&self.author, Some(self.cursor.0.clone()));

        res.get_author_feed(&self.client).await
    }

    async fn save_embeds(&mut self, res: Response) -> Result<(), anyhow::Error> {
        let (posts, cursor) = BlueskyPost::get_posts(res).await?;

        println!("Cursor is {cursor:?}");
        self.cursor = cursor;

        for post in &posts {
            post.store_images(&self.client).await?;
        }

        Ok(())
    }

    pub async fn crawl(&mut self) -> Result<(), anyhow::Error> {
        println!("Requesting.");
        let res = self.get_response().await?;
        println!("Got response.");
        self.save_embeds(res).await?;

        Ok(())
    }
}