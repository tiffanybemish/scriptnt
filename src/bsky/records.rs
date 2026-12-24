use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::utils::Base64;
use crate::patterns::*;

pub trait HasLexicon {
    fn nsid() -> NSID;
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "$type")]
pub enum Record {
    #[serde(rename = "app.bsky.feed.post")]
    AppBskyFeedPost(AppBskyFeedPost),
    #[serde(rename = "app.bsky.feed.like")]
    AppBskyFeedLike(AppBskyFeedLike),
    #[serde(untagged)]
    Unknown(Value)
}

// TODO: this can be generated too!

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedPost {
    pub created_at: Timestamp,
    // embed: ,
    // entities: ,
    // facets: Vec<AppBskyRichtextFacet>,
    // labels: ,
    // langs: ,
    // reply: ,
    // tags: ,
    pub text: String
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedLike {
    pub created_at: Timestamp,
    pub subject: StrongRef
}

impl HasLexicon for AppBskyFeedPost {
    fn nsid() -> NSID {
        NSID { nsid: "app.bsky.feed.post".to_owned() }
    }
}

impl HasLexicon for AppBskyFeedLike {
    fn nsid() -> NSID {
        NSID { nsid: "app.bsky.feed.like".to_owned() }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StrongRef {
    pub uri: RecordUri,
    pub cid: CID
}
