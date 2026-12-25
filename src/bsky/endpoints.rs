use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::patterns::*;

use crate::bsky::types::*;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedGetPostsParameters {
    pub uris: Vec<RecordUri>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedGetPostsOutput {
    pub posts: Vec<AppBskyFeedDefsPostView>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedGetFeedParameters {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    pub feed: RecordUri,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedGetFeedOutput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    pub feed: Vec<AppBskyFeedDefsFeedViewPost>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedGetPostThreadParameters {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_height: Option<u64>,
    pub uri: RecordUri,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedGetPostThreadOutput {
    pub thread: AppBskyFeedGetPostThreadOutputPropertyThread,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threadgate: Option<AppBskyFeedDefsThreadgateView>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorGetProfileParameters {
    pub actor: AtIdentifier,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorGetProfileOutput(pub AppBskyActorDefsProfileViewDetailed);

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ComAtprotoRepoDeleteRecordOutput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<ComAtprotoRepoDefsCommitMeta>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ComAtprotoRepoDeleteRecordInput {
    pub collection: NSID,
    pub repo: AtIdentifier,
    pub rkey: RKey,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_commit: Option<CID>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_record: Option<CID>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ComAtprotoRepoCreateRecordOutput {
    pub cid: CID,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<ComAtprotoRepoDefsCommitMeta>,
    pub uri: RecordUri,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation_status: Option<ComAtprotoRepoCreateRecordOutputPropertyValidationStatus>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ComAtprotoRepoCreateRecordInput {
    pub collection: NSID,
    pub record: Value,
    pub repo: AtIdentifier,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rkey: Option<RKey>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swap_commit: Option<CID>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validate: Option<bool>,
}

