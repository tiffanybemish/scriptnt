use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::patterns::{CID, DID, Handle, NSID, RecordUri};

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FeedViewPost {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed_context: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op_thread_post_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op_thread_post_index: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub req_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_ref: Option<ReplyRef>,
    pub post: PostView
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ReplyRef {
    pub message_id: String
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PostView {
    pub uri: RecordUri,
    pub cid: CID,
    pub author: ProfileViewBasic,
    pub record: Record,
    pub indexed_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_at: Option<Timestamp>,
    // embed: ,
    // labels: ,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<ViewerState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_count: Option<u32>,
    // threadgate: ,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repost_count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bookmark_count: Option<u32>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ViewerState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repost: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bookmarked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_muted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_disabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedding_disabled: Option<bool>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProfileViewBasic {
    pub did: DID,
    pub handle: Handle,
    // kind: ,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<Url>,
    // labels: ,
    // viewer: ,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    // associated: ,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_disabled: Option<bool>,
    // verification: ,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProfileViewDetailed {
    pub did: DID,
    pub handle: Handle,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<Url>,
    // labels: ,
    // viewer: ,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    // associated: ,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    // verification: ,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(untagged)]
pub enum PostEntry {
    ThreadViewPost(ThreadViewPost),
    NotFoundPost(NotFoundPost),
    BlockedPost(BlockedPost),
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ThreadViewPost {
    pub post: PostView,
    // thread_context: ,
    pub replies: Option<Vec<PostEntry>>,
    pub parent: Option<Box<PostEntry>>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct NotFoundPost {
    pub uri: RecordUri,
    pub not_found: bool
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BlockedPost {
    pub uri: RecordUri,
    pub blocked: bool,
    // author: ,
}

/// Lexica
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
