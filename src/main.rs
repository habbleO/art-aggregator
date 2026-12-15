mod author_feed;
mod author_feed_crawler;
mod author_feed_response;
mod bluesky_post;
mod cid_list;
mod image_download;
mod json;

use crate::author_feed_crawler::AuthorFeedCrawler;
use clap::Parser;
use tracing::info;
use tracing_appender::non_blocking::WorkerGuard;

const LOGS_DIR: &str = "logs";

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Arguments {
    /// The Bluesky user to crawl. Must be a valid handle.
    #[arg(short, long, value_name = "AUTHOR")]
    user: Option<String>,

    /// The max number of posts to search. Rounds up to the nearest hundred.
    #[arg(short, long, value_name = "NUMBER", default_value_t = 100)]
    max: usize,

    /// Include reposts from a different author.
    #[arg(short, long, default_value_t = false)]
    include_reposts: bool,

    /// Reset the index of currently stored posts.
    #[arg(short, long, default_value_t = false)]
    reset: bool,
}

/// Initializes a non-blocking logging system with the tracing crate. The WorkerGuard it returns
/// must live for as long as the program needs to log things, ideally it should only be dropped
/// when the main function returns, and the program exits.
fn initialize_logs() -> WorkerGuard {
    let _ = std::fs::create_dir_all(LOGS_DIR);

    let file_appender = tracing_appender::rolling::hourly("logs", "rolling");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);
    tracing_subscriber::fmt()
        .with_writer(non_blocking)
        .with_ansi(false)
        .with_level(false)
        .with_target(false)
        .with_timer(tracing_subscriber::fmt::time::ChronoLocal::new(
            "[%Y-%m-%d %H:%M:%S]".to_owned(),
        ))
        .init();

    guard
}

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    // Get command line arguments.
    let args = Arguments::parse();

    // Setup logging.
    let _guard = initialize_logs();

    if args.reset {
        info!(
            "Resetting {} to reset stored images.",
            cid_list::CidList::DEFAULT_PATH
        );

        let res = std::fs::remove_file(cid_list::CidList::DEFAULT_PATH);

        match res {
            Ok(()) => {
                info!("Deleted {} successfully.", cid_list::CidList::DEFAULT_PATH)
            }
            Err(_) => {
                info!(
                    "Failed to delete {}. Maybe it wasn't present?",
                    cid_list::CidList::DEFAULT_PATH
                )
            }
        };
    } else {
        // Handle of user to crawl.
        let handle = args.user.expect("Please input a user handle.");

        // Crawler to repeatedly request posts.
        let mut crawler = AuthorFeedCrawler::new(&handle, args.max, args.include_reposts)?;

        crawler.run().await?;
    }

    info!("Ending process.");
    Ok(())
}
