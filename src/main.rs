mod author_feed;
mod author_feed_crawler;
mod author_feed_response;
mod bluesky_post;
mod cid_list;
mod image_download;
mod json;

#[cfg(test)]
mod tests {
    mod bluesky_post_tests;
    mod cid_list_tests;
}

use crate::author_feed_crawler::AuthorFeedCrawler;

/// Setup all files and things needed for things to work. Currently unused
fn setup() {}

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    setup();

    // Crawler to repeatedly request posts.
    let mut crawler = AuthorFeedCrawler::new("nthcircle.bsky.social")?;

    for _ in 0..6 {
        crawler.crawl().await?;
        println!("Finished crawl.");
        std::thread::sleep(std::time::Duration::from_secs(1));
    }

    println!("Done!");

    Ok(())
}
