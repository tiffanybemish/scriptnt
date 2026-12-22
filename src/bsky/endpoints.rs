use serde::{Deserialize, Serialize};

use crate::{bsky::{self, ProfileViewBasic}, patterns::{DID, Handle}};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedGetFeed {
    pub feed: Vec<bsky::FeedViewPost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorGetProfile(pub ProfileViewBasic);

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedGetPostThread {
    pub thread: bsky::PostEntry,
    // threadgate: ,
}
