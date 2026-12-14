use reqwest::Response;
use serde::Deserialize;

#[derive(Deserialize, Clone, Debug)]
pub struct BlueskyResponse {
    pub feed: Vec<FeedViewPost>,
    pub cursor: Option<String>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct FeedViewPost {
    pub post: PostView,
}

#[derive(Deserialize, Clone, Debug)]
pub struct PostView {
    pub uri: String,
    pub cid: String,
    pub author: AuthorView,
    pub record: Option<RecordView>,
    pub embed: Option<EmbedView>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct AuthorView {
    pub did: String,
    pub handle: String,
    #[serde(rename = "displayName")]
    pub display_name: Option<String>,
    pub pronouns: Option<String>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct RecordView {
    pub text: Option<String>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct EmbedView {
    pub images: Option<Vec<ImageView>>,
    pub media: Option<MediaView>,
    pub record: Option<EmbedRecordView>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct MediaView {
    pub images: Option<Vec<ImageView>>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct EmbedRecordView {
    pub record: Option<EmbedRecordRecordView>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct EmbedRecordRecordView {
    pub uri: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct ImageView {
    pub alt: Option<String>,
    pub fullsize: String,
}

impl BlueskyResponse {
    pub fn build(text: &str) -> Result<Self, anyhow::Error> {
        let result: BlueskyResponse = serde_json::from_str(text)?;

        Ok(result)
    }

    pub async fn fetch_response(res: Response) -> Result<String, anyhow::Error> {
        Ok(res.text().await?)
    }
}
