use serde::{Deserialize, Serialize};

use crate::{bsky::{self}, patterns::{CID, DID, Handle, NSID, RKey, RecordUri}};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedGetFeed {
    pub feed: Vec<bsky::FeedViewPost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorGetProfile(pub bsky::ProfileViewBasic);

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedGetPostThread {
    pub thread: bsky::PostEntry,
    // threadgate: ,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedGetPosts {
    pub posts: Vec<bsky::PostView>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ComAtprotoRepoCreateRecord {
    pub uri: RecordUri,
    pub cid: CID
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ComAtprotoRepoDeleteRecord {}

/// --- FOR SENDING ---

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct XprcComAtprotoRepoCreateRecord {
    pub collection: NSID,
    pub record: bsky::Record,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validate: Option<bool>,
    pub repo: DID,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rkey: Option<RKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_commit: Option<CID>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct XprcComAtprotoRepoDeleteRecord {
    pub collection: NSID,
    pub repo: DID,
    pub rkey: RKey,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_commit: Option<CID>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_record: Option<CID>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct XrpcAppBskyFeedGetPosts {
    pub uris: Vec<RecordUri>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct XrpcAppBskyFeedGetFeed {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    pub feed: RecordUri
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct XrpcAppBskyFeedGetPostThread {
    pub uri: RecordUri,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_height: Option<u32>
}
