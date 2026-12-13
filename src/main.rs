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

    /// Whether to reset the index of currently stored posts.
    #[arg(short, long, default_value_t = false)]
    reset: bool,
}

/// Setup all files and things needed for things to work, and relevant arguments (like -r).
fn setup(args: &Arguments) {
    if args.reset {
        std::fs::remove_file("cids.json").expect("Could not remove post index file.");
    }
}

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    // Get command line arguments.
    let args = Arguments::parse();

    // Setup.
    setup(&args);

    if args.reset {
        let _  = std::fs::remove_file("cids.json");
    } else {
        // Handle of user to crawl.
        let handle = args.user.expect("Please input a user handle.");

        // Crawler to repeatedly request posts.
        let mut crawler = AuthorFeedCrawler::new(&handle)?;

        for _ in 0..6 {
            crawler.crawl().await?;
            println!("Finished crawl.");
            std::thread::sleep(std::time::Duration::from_secs(2));
        }

        println!("Done!");
    }

    Ok(())
}
