mod json;

use reqwest::{Client, Response};

struct AuthorFeedRequest {
    actor: String,
    limit: u8,
    cursor: String,
    filter: Option<String>
}

impl AuthorFeedRequest {
    pub fn build(actor: String, limit: u8, cursor: String, filter: Option<String>) -> Option<Self> {
        match limit {
            101.. => None,
            _ => Some(Self {actor, limit, cursor, filter})
        }
    }

    pub fn build_simple(actor: &str, cursor: Option<String>) -> Self {
        let actor_owned = actor.to_owned();
        let cursor_owned = match cursor {
            Some(c) => c,
            None => String::from("")
        };

        Self::build(actor_owned, 10, cursor_owned, None).expect("????")
    }

    async fn get_author_feed(&self, cli: &Client) -> Result<Response, anyhow::Error> {

        let actor = self.actor.as_str();
        let limit_owned = self.limit.to_string();
        let cursor = self.cursor.as_str();
        let filter = match &self.filter {
            Some(f) => f.to_owned(),
            None => String::from("")
        };


        let res = cli
        .get("https://public.api.bsky.app/xrpc/app.bsky.feed.getAuthorFeed")
        .query(&[("actor", actor), ("limit", &limit_owned), ("cursor", cursor), ("filter", &filter)])
        .send().await?;

        return Ok(res);
    }
}


#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    let cli = Client::new();
    let res: Response;

    let actor = String::from("nthcircle.bsky.social");

    let test_request= AuthorFeedRequest::build_simple(&actor, None);

    res = test_request.get_author_feed(&cli).await?;

    println!("{}\n\n\n", res.status());

    let text = res.text().await?;
    
    println!("{}", json::format_json(&text));
    
    
    Ok(())
}
