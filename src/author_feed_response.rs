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
#[serde(tag = "$type")]
pub enum EmbedView {
    #[serde(rename = "app.bsky.embed.images#view")]
    Images { images: Vec<ImageView> },

    #[serde(rename = "app.bsky.embed.record#view")]
    Record { record: QuotedItem },

    #[serde(rename = "app.bsky.embed.recordWithMedia#view")]
    RecordWithMedia {
        media: MediaView,
        record: QuotedWrapper,
    },

    #[serde(other)]
    Unknown,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(tag = "$type")]
pub enum QuotedItem {
    #[serde(rename = "app.bsky.embed.record#viewRecord")]
    Post(QuotedPost),

    #[serde(other)]
    Unknown,
}

#[derive(Deserialize, Clone, Debug)]
pub struct QuotedWrapper {
    pub record: QuotedItem,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(tag = "$type")]
pub enum MediaView {
    #[serde(rename = "app.be.embed.images#view")]
    Images { images: Vec<ImageView> },

    #[serde(other)]
    Other,
}

#[allow(dead_code)]
#[derive(Deserialize, Clone, Debug)]
pub struct QuotedPost {
    pub uri: String,
    pub cid: String,
    pub author: AuthorView,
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
        Ok(res.error_for_status()?.text().await?)
    }
}

impl EmbedView {
    pub fn images(&self) -> Vec<ImageView> {
        match self {
            EmbedView::Images { images } => images.clone(),
            EmbedView::Record { record: _ } => Vec::new(),
            EmbedView::RecordWithMedia { media, record: _ } => media.clone().images(),
            EmbedView::Unknown => Vec::new(),
        }
    }

    pub fn quote_post(&self) -> Option<QuotedItem> {
        match self {
            EmbedView::Record { record } => Some(record.clone()),
            EmbedView::RecordWithMedia { record, media: _ } => Some(record.record.clone()),
            _ => None,
        }
    }

    pub fn quote_uri(&self) -> Option<String> {
        if let Some(q) = self.quote_post() {
            match q {
                QuotedItem::Post(quoted) => Some(quoted.uri),
                QuotedItem::Unknown => None,
            }
        } else {
            None
        }
    }
}

impl MediaView {
    pub fn images(self) -> Vec<ImageView> {
        match self {
            MediaView::Images { images } => images,
            MediaView::Other => Vec::new(),
        }
    }
}
