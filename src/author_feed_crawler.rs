use crate::author_feed::AuthorFeedRequest;
use crate::bluesky_post::{BlueskyPost, Cursor};
use crate::cid_list::CidList;
use reqwest::{Client, Response};
use tracing::info;

pub struct AuthorFeedCrawler {
    author: String,
    cursor: Option<Cursor>,
    client: Client,
    cid_list: CidList,
    max_posts: usize,
    include_reposts: bool,
}

impl AuthorFeedCrawler {
    /// Creates a new AuthorFeedCrawler instance. Expects `handle` to be a valid Bluesky handle.
    pub fn new(handle: &str, max: usize, include_reposts: bool) -> Result<Self, anyhow::Error> {
        // Rounds args.max up to the nearest multiple of 100.
        let max_posts = Self::round_max_posts(max);

        Ok(Self {
            author: handle.to_owned(),
            cursor: Some(Cursor(String::new())),
            client: Client::new(),
            cid_list: CidList::build_default()?,
            max_posts,
            include_reposts,
        })
    }

    /// Gets a response from the Bluesky servers.
    async fn get_response(&self) -> Result<Response, anyhow::Error> {
        // Request of 100 posts.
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
    async fn crawl(&mut self) -> Result<bool, anyhow::Error> {
        if self.cursor.is_none() {
            return Ok(false);
        }

        info!("Requesting feed from {}.", self.author);
        let res = self.get_response().await?;
        info!("Got response from {}.", self.author);

        let (mut posts, cursor) = self.get_posts(res).await?;

        posts = self.filter_posts(posts);

        self.update_cursor(cursor);
        self.save_embeds(posts.iter().collect()).await?;

        Ok(true)
    }

    /// Filters the posts based on different predicates. By default, uses self.include_resposts to
    /// filter out reposts from other accounts if it is false.
    fn filter_posts(&self, posts: Vec<BlueskyPost>) -> Vec<BlueskyPost> {
        if !self.include_reposts {
            posts
                .into_iter()
                .filter(|p| p.author().handle() == self.author)
                .collect()
        } else {
            posts
        }
    }

    /// Runs the crawler with the specified author, max posts, and other settings.
    pub async fn run(&mut self) -> Result<(), anyhow::Error> {
        // Number of calls to make.
        let rounds = self.max_posts / 100;

        for i in 0..rounds {
            self.crawl().await?;
            println!("Finished request.");
            info!("Finished round {i} of {rounds} from {}.", self.author);
            //std::thread::sleep(std::time::Duration::from_secs(5));
        }

        println!("Done!");
        info!("Finished crawling {}.", self.author);

        Ok(())
    }

    /// Rounds `max` up to the nearest multiple of 100.
    fn round_max_posts(max: usize) -> usize {
        100 * (max / 100) + { if !max.is_multiple_of(100) { 100 } else { 0 } }
    }
}

#[cfg(test)]
mod tests {
    use super::AuthorFeedCrawler;

    #[test]
    fn test_max_posts() {
        assert_eq!(0, AuthorFeedCrawler::round_max_posts(0));
        assert_eq!(100, AuthorFeedCrawler::round_max_posts(1));
        assert_eq!(100, AuthorFeedCrawler::round_max_posts(2));
        assert_eq!(100, AuthorFeedCrawler::round_max_posts(100));

        assert_eq!(200, AuthorFeedCrawler::round_max_posts(101));
        assert_eq!(200, AuthorFeedCrawler::round_max_posts(150));
        assert_eq!(200, AuthorFeedCrawler::round_max_posts(200));

        assert_eq!(300, AuthorFeedCrawler::round_max_posts(299));
    }
}