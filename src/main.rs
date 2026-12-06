mod cid_list;
mod image_download;
mod json;
mod bluesky_post;
mod author_feed;
mod author_feed_crawler;

use crate::author_feed_crawler::AuthorFeedCrawler;

fn setup() {
    let _ = std::fs::File::create_new(cid_list::CidList::CIDS_FILE);
}

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    setup();

    let mut crawler = AuthorFeedCrawler::new("nthcircle.bsky.social");

    for _ in 0..2 {
        crawler.crawl().await?;
        std::thread::sleep(std::time::Duration::from_secs(3));
    }

    Ok(())
}
