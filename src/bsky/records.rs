use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::patterns::*;

use crate::bsky::types::*;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedLike {
    pub created_at: Timestamp,
    pub subject: ComAtprotoRepoStrongRef,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<ComAtprotoRepoStrongRef>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedPost {
    pub created_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embed: Option<AppBskyFeedPostPropertyEmbed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<AppBskyFeedPostEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facets: Option<Vec<AppBskyRichtextFacet>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<AppBskyFeedPostPropertyLabels>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub langs: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<AppBskyFeedPostReplyRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<AppBskyFeedPostTopic>,
}


#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "$type")]
pub enum Record {
    #[serde(rename = "app.bsky.feed.like")]
    AppBskyFeedLike(AppBskyFeedLike),
    #[serde(rename = "app.bsky.feed.post")]
    AppBskyFeedPost(AppBskyFeedPost),
    #[serde(untagged)]
    Unknown(Value)
}
