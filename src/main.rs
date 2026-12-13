mod author_feed;
mod author_feed_crawler;
mod author_feed_response;
mod bluesky_post;
mod cid_list;
mod image_download;
mod json;

use crate::author_feed_crawler::AuthorFeedCrawler;
use clap::Parser;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Arguments {
    /// The Bluesky user to crawl.
    #[arg(short, long, value_name = "AUTHOR")]
    user: Option<String>,

    /// The max number of posts to search
    #[arg(short, long, value_name = "NUMBER", default_value_t = 100)]
    max: u32,

    /// Whether to include reposts from a different author.
    #[arg(short, long, default_value_t = false)]
    include_reposts: bool,

    /// Whether to reset the index of currently stored posts.
    #[arg(short, long, default_value_t = false)]
    reset: bool,
}

/// Setup all files and things needed for things to work, and relevant arguments (like -r).
fn setup(args: &Arguments) {
    if args.reset {
        let _ = std::fs::remove_file("cids.json");
    }
}

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    // Get command line arguments.
    let args = Arguments::parse();

    // Setup.
    setup(&args);

    if args.reset {
        let _ = std::fs::remove_file("cids.json");
    } else {
        // Handle of user to crawl.
        let handle = args.user.expect("Please input a user handle.");

        // Crawler to repeatedly request posts.
        let mut crawler = AuthorFeedCrawler::new(&handle, args.max, args.include_reposts)?;

        crawler.run().await?;
    }

    Ok(())
}
