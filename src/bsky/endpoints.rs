use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::utils::Base64;
use crate::patterns::*;

use crate::bsky::types::*;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PostComAtprotoRepoCreateRecordBody {
    pub repo: AtIdentifier,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rkey: Option<RKey>,
    pub record: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validate: Option<bool>,
    pub collection: NSID,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_commit: Option<CID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PostComAtprotoRepoCreateRecord200 {
    pub cid: CID,
    pub uri: RecordUri,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<ComAtprotoRepoDefsCommitMeta>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation_status: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GetAppBskyFeedGetPostsParameters {
    pub uris: Vec<RecordUri>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GetAppBskyFeedGetPosts200 {
    pub posts: Vec<AppBskyFeedDefsPostView>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GetAppBskyFeedGetFeedParameters {
    pub feed: RecordUri,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GetAppBskyFeedGetFeed200 {
    pub feed: Vec<AppBskyFeedDefsFeedViewPost>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GetAppBskyActorGetProfileParameters {
    pub actor: AtIdentifier,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GetAppBskyActorGetProfile200(pub AppBskyActorDefsProfileViewDetailed);

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PostComAtprotoRepoDeleteRecordBody {
    pub repo: AtIdentifier,
    pub rkey: RKey,
    pub collection: NSID,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_commit: Option<CID>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_record: Option<CID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PostComAtprotoRepoDeleteRecord200 {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<ComAtprotoRepoDefsCommitMeta>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GetAppBskyFeedGetPostThreadParameters {
    pub uri: RecordUri,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_height: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum GetAppBskyFeedGetPostThread200PropertyThread {
    #[serde(rename = "app.bsky.feed.defs.threadViewPost")]
    ThreadViewPost(AppBskyFeedDefsThreadViewPost),
    #[serde(rename = "app.bsky.feed.defs.notFoundPost")]
    NotFoundPost(AppBskyFeedDefsNotFoundPost),
    #[serde(rename = "app.bsky.feed.defs.blockedPost")]
    BlockedPost(AppBskyFeedDefsBlockedPost),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GetAppBskyFeedGetPostThread200 {
    pub thread: GetAppBskyFeedGetPostThread200PropertyThread,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threadgate: Option<AppBskyFeedDefsThreadgateView>,
}

