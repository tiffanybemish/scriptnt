use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::utils::Base64;
use crate::patterns::*;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ComAtprotoRepoDefsCommitMeta {
    pub cid: CID,
    pub rev: TID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedDefsAspectRatio {
    pub width: u64,
    pub height: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedImagesViewImage {
    pub alt: String,
    pub thumb: Url,
    pub fullsize: Url,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<AppBskyEmbedDefsAspectRatio>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedImagesView {
    pub images: Vec<AppBskyEmbedImagesViewImage>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedVideoView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    pub cid: CID,
    pub playlist: Url,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<Url>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<AppBskyEmbedDefsAspectRatio>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub presentation: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedGalleryViewImage {
    pub alt: String,
    pub fullsize: Url,
    pub thumbnail: Url,
    pub aspect_ratio: AppBskyEmbedDefsAspectRatio,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyEmbedGalleryViewPropertyItemsArrayItem {
    #[serde(rename = "app.bsky.embed.gallery.viewImage")]
    ViewImage(AppBskyEmbedGalleryViewImage),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedGalleryView {
    pub items: Vec<AppBskyEmbedGalleryViewPropertyItemsArrayItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ComAtprotoLabelDefsLabel {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cid: Option<CID>,
    pub cts: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exp: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neg: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sig: Option<Base64>,
    pub src: DID,
    pub uri: String,
    pub val: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ver: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyActorDefsStatusViewPropertyEmbed {
    #[serde(rename = "app.bsky.embed.external.view")]
    View(Box<AppBskyEmbedExternalView>),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsStatusView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cid: Option<CID>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embed: Option<AppBskyActorDefsStatusViewPropertyEmbed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    pub record: Value,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_disabled: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyGraphDefsListViewerState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_list_opt_out: Option<RecordUri>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyGraphDefsListPurpose {
    #[serde(rename = "app.bsky.graph.defs.modlist")]
    Modlist,
    #[serde(rename = "app.bsky.graph.defs.curatelist")]
    Curatelist,
    #[serde(rename = "app.bsky.graph.defs.referencelist")]
    Referencelist,
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyGraphDefsListViewBasic {
    pub cid: CID,
    pub uri: RecordUri,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<Url>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<AppBskyGraphDefsListViewerState>,
    pub purpose: AppBskyGraphDefsListPurpose,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indexed_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_item_count: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsKnownFollowers {
    pub count: i64,
    pub followers: Vec<Box<AppBskyActorDefsProfileViewBasic>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyNotificationDefsActivitySubscription {
    pub post: bool,
    pub reply: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsViewerState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocking: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked_by: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub following: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followed_by: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted_by_list: Option<AppBskyGraphDefsListViewBasic>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocking_by_list: Option<AppBskyGraphDefsListViewBasic>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_followers: Option<AppBskyActorDefsKnownFollowers>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted_only_reposts: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muted_only_quoteposts: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_subscription: Option<AppBskyNotificationDefsActivitySubscription>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsProfileAssociatedChat {
    pub allow_incoming: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_group_invites: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsProfileAssociatedGerm {
    pub message_me_url: Url,
    pub show_button_to: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsProfileAssociatedActivitySubscription {
    pub allow_subscriptions: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsProfileAssociated {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat: Option<AppBskyActorDefsProfileAssociatedChat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub germ: Option<AppBskyActorDefsProfileAssociatedGerm>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labeler: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedgens: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starter_packs: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activity_subscription: Option<AppBskyActorDefsProfileAssociatedActivitySubscription>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsVerificationView {
    pub uri: RecordUri,
    pub issuer: DID,
    pub is_valid: bool,
    pub created_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer_handle: Option<Handle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issuer_display_name: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsVerificationState {
    pub verifications: Vec<AppBskyActorDefsVerificationView>,
    pub verified_status: String,
    pub trusted_verifier_status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsProfileViewBasic {
    pub did: DID,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debug: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<Url>,
    pub handle: Handle,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AppBskyActorDefsStatusView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<AppBskyActorDefsViewerState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pronouns: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated: Option<AppBskyActorDefsProfileAssociated>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification: Option<AppBskyActorDefsVerificationState>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalViewArticleViewerState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_likers: Option<Vec<AppBskyActorDefsProfileViewBasic>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_liker_count: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalViewArticlePublicationTheme {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreground: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_foreground: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalViewArticlePublicationViewerState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_subscribers: Option<Vec<AppBskyActorDefsProfileViewBasic>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_subscriber_count: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ComAtprotoRepoStrongRef {
    pub cid: CID,
    pub uri: RecordUri,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalViewArticlePublication {
    pub uri: Url,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<Url>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<Url>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<AppBskyEmbedExternalViewArticlePublicationTheme>,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<AppBskyEmbedExternalViewArticlePublicationViewerState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscribers: Option<Vec<AppBskyActorDefsProfileViewBasic>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_refs: Option<Vec<ComAtprotoRepoStrongRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_profiles: Option<Vec<AppBskyActorDefsProfileViewBasic>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalViewArticle {
    pub uri: Url,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<Url>,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<AppBskyEmbedExternalViewArticleViewerState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher: Option<AppBskyEmbedExternalViewArticlePublication>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reading_time: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_refs: Option<Vec<ComAtprotoRepoStrongRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_profiles: Option<Vec<AppBskyActorDefsProfileViewBasic>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalViewGalleryImage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    pub fullsize: Url,
    pub thumbnail: Url,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<AppBskyEmbedDefsAspectRatio>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyEmbedExternalViewGalleryPropertyItemsArrayItem {
    #[serde(rename = "app.bsky.embed.external.viewGalleryImage")]
    ViewGalleryImage(AppBskyEmbedExternalViewGalleryImage),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalViewGalleryViewerState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_likers: Option<Vec<AppBskyActorDefsProfileViewBasic>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_liker_count: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalViewGallery {
    pub uri: Url,
    pub items: Vec<AppBskyEmbedExternalViewGalleryPropertyItemsArrayItem>,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<AppBskyEmbedExternalViewGalleryViewerState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_refs: Option<Vec<ComAtprotoRepoStrongRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_profiles: Option<Vec<AppBskyActorDefsProfileViewBasic>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalViewLivestream {
    pub uri: Url,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<Url>,
    pub title: String,
    pub active: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider_id: Option<String>,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_refs: Option<Vec<ComAtprotoRepoStrongRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_profiles: Option<Vec<AppBskyActorDefsProfileViewBasic>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyEmbedExternalViewPropertyData {
    #[serde(rename = "app.bsky.embed.external.viewArticle")]
    ViewArticle(AppBskyEmbedExternalViewArticle),
    #[serde(rename = "app.bsky.embed.external.viewArticlePublication")]
    ViewArticlePublication(AppBskyEmbedExternalViewArticlePublication),
    #[serde(rename = "app.bsky.embed.external.viewGallery")]
    ViewGallery(AppBskyEmbedExternalViewGallery),
    #[serde(rename = "app.bsky.embed.external.viewLivestream")]
    ViewLivestream(AppBskyEmbedExternalViewLivestream),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalColorRGB {
    pub b: u64,
    pub g: u64,
    pub r: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalViewExternalSourceTheme {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_rgb: Option<AppBskyEmbedExternalColorRGB>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_rgb: Option<AppBskyEmbedExternalColorRGB>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foreground_rgb: Option<AppBskyEmbedExternalColorRGB>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_foreground_rgb: Option<AppBskyEmbedExternalColorRGB>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalViewExternalSource {
    pub uri: Url,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<Url>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<AppBskyEmbedExternalViewExternalSourceTheme>,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalViewExternal {
    pub uri: Url,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumb: Option<Url>,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<AppBskyEmbedExternalViewExternalSource>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<Timestamp>,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reading_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_refs: Option<Vec<ComAtprotoRepoStrongRef>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_profiles: Option<Vec<AppBskyActorDefsProfileViewBasic>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedExternalView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<AppBskyEmbedExternalViewPropertyData>,
    pub external: AppBskyEmbedExternalViewExternal,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyEmbedRecordWithMediaViewPropertyMedia {
    #[serde(rename = "app.bsky.embed.images.view")]
    ImagesView(AppBskyEmbedImagesView),
    #[serde(rename = "app.bsky.embed.video.view")]
    VideoView(AppBskyEmbedVideoView),
    #[serde(rename = "app.bsky.embed.gallery.view")]
    GalleryView(AppBskyEmbedGalleryView),
    #[serde(rename = "app.bsky.embed.external.view")]
    ExternalView(AppBskyEmbedExternalView),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedRecordWithMediaView {
    pub media: AppBskyEmbedRecordWithMediaViewPropertyMedia,
    pub record: Box<AppBskyEmbedRecordView>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyEmbedRecordViewRecordPropertyEmbedsArrayItem {
    #[serde(rename = "app.bsky.embed.images.view")]
    ImagesView(AppBskyEmbedImagesView),
    #[serde(rename = "app.bsky.embed.video.view")]
    VideoView(AppBskyEmbedVideoView),
    #[serde(rename = "app.bsky.embed.gallery.view")]
    GalleryView(AppBskyEmbedGalleryView),
    #[serde(rename = "app.bsky.embed.external.view")]
    ExternalView(AppBskyEmbedExternalView),
    #[serde(rename = "app.bsky.embed.record.view")]
    RecordView(Box<AppBskyEmbedRecordView>),
    #[serde(rename = "app.bsky.embed.recordWithMedia.view")]
    RecordWithMediaView(AppBskyEmbedRecordWithMediaView),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedRecordViewRecord {
    pub cid: CID,
    pub uri: RecordUri,
    pub value: Value,
    pub author: AppBskyActorDefsProfileViewBasic,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embeds: Option<Vec<AppBskyEmbedRecordViewRecordPropertyEmbedsArrayItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_at: Option<Timestamp>,
    pub indexed_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repost_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op_thread_post_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op_thread_post_index: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedRecordViewNotFound {
    pub uri: RecordUri,
    pub not_found: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsBlockedAuthor {
    pub did: DID,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<AppBskyActorDefsViewerState>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedRecordViewBlocked {
    pub uri: RecordUri,
    pub author: AppBskyFeedDefsBlockedAuthor,
    pub blocked: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedRecordViewDetached {
    pub uri: RecordUri,
    pub detached: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsGeneratorViewerState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like: Option<RecordUri>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsProfileView {
    pub did: DID,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debug: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<Url>,
    pub handle: Handle,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AppBskyActorDefsStatusView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<AppBskyActorDefsViewerState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pronouns: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indexed_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated: Option<AppBskyActorDefsProfileAssociated>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification: Option<AppBskyActorDefsVerificationState>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyRichtextFacetByteSlice {
    pub byte_end: u64,
    pub byte_start: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyRichtextFacetMention {
    pub did: DID,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyRichtextFacetLink {
    pub uri: Url,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyRichtextFacetTag {
    pub tag: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyRichtextFacetPropertyFeaturesArrayItem {
    #[serde(rename = "app.bsky.richtext.facet.mention")]
    Mention(AppBskyRichtextFacetMention),
    #[serde(rename = "app.bsky.richtext.facet.link")]
    Link(AppBskyRichtextFacetLink),
    #[serde(rename = "app.bsky.richtext.facet.tag")]
    Tag(AppBskyRichtextFacetTag),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyRichtextFacet {
    pub index: AppBskyRichtextFacetByteSlice,
    pub features: Vec<AppBskyRichtextFacetPropertyFeaturesArrayItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsGeneratorView {
    pub cid: CID,
    pub did: DID,
    pub uri: RecordUri,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<Url>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<AppBskyFeedDefsGeneratorViewerState>,
    pub creator: AppBskyActorDefsProfileView,
    pub indexed_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub display_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_facets: Option<Vec<AppBskyRichtextFacet>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accepts_interactions: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyGraphDefsListView {
    pub cid: CID,
    pub uri: RecordUri,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<Url>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<AppBskyGraphDefsListViewerState>,
    pub creator: AppBskyActorDefsProfileView,
    pub purpose: AppBskyGraphDefsListPurpose,
    pub indexed_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_item_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description_facets: Option<Vec<AppBskyRichtextFacet>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyLabelerDefsLabelerViewerState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like: Option<RecordUri>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyLabelerDefsLabelerView {
    pub cid: CID,
    pub uri: RecordUri,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<AppBskyLabelerDefsLabelerViewerState>,
    pub creator: AppBskyActorDefsProfileView,
    pub indexed_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like_count: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyGraphDefsStarterPackViewBasic {
    pub cid: CID,
    pub uri: RecordUri,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    pub record: Value,
    pub creator: AppBskyActorDefsProfileViewBasic,
    pub indexed_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_item_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joined_week_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joined_all_time_count: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyEmbedRecordViewPropertyRecord {
    #[serde(rename = "app.bsky.embed.record.viewRecord")]
    ViewRecord(AppBskyEmbedRecordViewRecord),
    #[serde(rename = "app.bsky.embed.record.viewNotFound")]
    ViewNotFound(AppBskyEmbedRecordViewNotFound),
    #[serde(rename = "app.bsky.embed.record.viewBlocked")]
    ViewBlocked(AppBskyEmbedRecordViewBlocked),
    #[serde(rename = "app.bsky.embed.record.viewDetached")]
    ViewDetached(AppBskyEmbedRecordViewDetached),
    #[serde(rename = "app.bsky.feed.defs.generatorView")]
    GeneratorView(AppBskyFeedDefsGeneratorView),
    #[serde(rename = "app.bsky.graph.defs.listView")]
    ListView(AppBskyGraphDefsListView),
    #[serde(rename = "app.bsky.labeler.defs.labelerView")]
    LabelerView(AppBskyLabelerDefsLabelerView),
    #[serde(rename = "app.bsky.graph.defs.starterPackViewBasic")]
    StarterPackViewBasic(AppBskyGraphDefsStarterPackViewBasic),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyEmbedRecordView {
    pub record: AppBskyEmbedRecordViewPropertyRecord,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyFeedDefsPostViewPropertyEmbed {
    #[serde(rename = "app.bsky.embed.images.view")]
    ImagesView(AppBskyEmbedImagesView),
    #[serde(rename = "app.bsky.embed.video.view")]
    VideoView(AppBskyEmbedVideoView),
    #[serde(rename = "app.bsky.embed.gallery.view")]
    GalleryView(AppBskyEmbedGalleryView),
    #[serde(rename = "app.bsky.embed.external.view")]
    ExternalView(AppBskyEmbedExternalView),
    #[serde(rename = "app.bsky.embed.record.view")]
    RecordView(AppBskyEmbedRecordView),
    #[serde(rename = "app.bsky.embed.recordWithMedia.view")]
    RecordWithMediaView(AppBskyEmbedRecordWithMediaView),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsKnownLikers {
    pub count: i64,
    pub actors: Vec<AppBskyActorDefsProfileViewBasic>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsViewerState {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repost: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bookmarked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub known_likers: Option<AppBskyFeedDefsKnownLikers>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_muted: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_disabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embedding_disabled: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsThreadgateView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cid: Option<CID>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<RecordUri>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lists: Option<Vec<AppBskyGraphDefsListViewBasic>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record: Option<Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsPostView {
    pub cid: CID,
    pub uri: RecordUri,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debug: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub embed: Option<AppBskyFeedDefsPostViewPropertyEmbed>,
    pub author: AppBskyActorDefsProfileViewBasic,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    pub record: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<AppBskyFeedDefsViewerState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_at: Option<Timestamp>,
    pub indexed_at: Timestamp,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub like_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threadgate: Option<AppBskyFeedDefsThreadgateView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repost_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bookmark_count: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsNotFoundPost {
    pub uri: RecordUri,
    pub not_found: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsBlockedPost {
    pub uri: RecordUri,
    pub author: AppBskyFeedDefsBlockedAuthor,
    pub blocked: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyFeedDefsReplyRefPropertyRoot {
    #[serde(rename = "app.bsky.feed.defs.postView")]
    PostView(AppBskyFeedDefsPostView),
    #[serde(rename = "app.bsky.feed.defs.notFoundPost")]
    NotFoundPost(AppBskyFeedDefsNotFoundPost),
    #[serde(rename = "app.bsky.feed.defs.blockedPost")]
    BlockedPost(AppBskyFeedDefsBlockedPost),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyFeedDefsReplyRefPropertyParent {
    #[serde(rename = "app.bsky.feed.defs.postView")]
    PostView(AppBskyFeedDefsPostView),
    #[serde(rename = "app.bsky.feed.defs.notFoundPost")]
    NotFoundPost(AppBskyFeedDefsNotFoundPost),
    #[serde(rename = "app.bsky.feed.defs.blockedPost")]
    BlockedPost(AppBskyFeedDefsBlockedPost),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsReplyRef {
    pub root: AppBskyFeedDefsReplyRefPropertyRoot,
    pub parent: AppBskyFeedDefsReplyRefPropertyParent,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grandparent_author: Option<AppBskyActorDefsProfileViewBasic>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsReasonRepost {
    pub by: AppBskyActorDefsProfileViewBasic,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cid: Option<CID>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uri: Option<RecordUri>,
    pub indexed_at: Timestamp,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsReasonPin {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyFeedDefsFeedViewPostPropertyReason {
    #[serde(rename = "app.bsky.feed.defs.reasonRepost")]
    ReasonRepost(AppBskyFeedDefsReasonRepost),
    #[serde(rename = "app.bsky.feed.defs.reasonPin")]
    ReasonPin(AppBskyFeedDefsReasonPin),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsFeedViewPost {
    pub post: AppBskyFeedDefsPostView,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply: Option<AppBskyFeedDefsReplyRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub req_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<AppBskyFeedDefsFeedViewPostPropertyReason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feed_context: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op_thread_post_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op_thread_post_index: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsProfileLinkView {
    pub cid: CID,
    pub uri: RecordUri,
    pub url: Url,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<Url>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyActorDefsProfileViewDetailed {
    pub did: DID,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debug: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<AppBskyActorDefsProfileLinkView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar: Option<Url>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banner: Option<Url>,
    pub handle: Handle,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<ComAtprotoLabelDefsLabel>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<AppBskyActorDefsStatusView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub viewer: Option<AppBskyActorDefsViewerState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pronouns: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub indexed_at: Option<Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated: Option<AppBskyActorDefsProfileAssociated>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned_post: Option<ComAtprotoRepoStrongRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub posts_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub follows_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verification: Option<AppBskyActorDefsVerificationState>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub followers_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joined_via_starter_pack: Option<AppBskyGraphDefsStarterPackViewBasic>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyFeedDefsThreadViewPostPropertyParent {
    #[serde(rename = "app.bsky.feed.defs.threadViewPost")]
    ThreadViewPost(Box<AppBskyFeedDefsThreadViewPost>),
    #[serde(rename = "app.bsky.feed.defs.notFoundPost")]
    NotFoundPost(AppBskyFeedDefsNotFoundPost),
    #[serde(rename = "app.bsky.feed.defs.blockedPost")]
    BlockedPost(AppBskyFeedDefsBlockedPost),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "$type")]
pub enum AppBskyFeedDefsThreadViewPostPropertyRepliesArrayItem {
    #[serde(rename = "app.bsky.feed.defs.threadViewPost")]
    ThreadViewPost(Box<AppBskyFeedDefsThreadViewPost>),
    #[serde(rename = "app.bsky.feed.defs.notFoundPost")]
    NotFoundPost(AppBskyFeedDefsNotFoundPost),
    #[serde(rename = "app.bsky.feed.defs.blockedPost")]
    BlockedPost(AppBskyFeedDefsBlockedPost),
    #[serde(untagged)]
    Unknown(Value)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsThreadContext {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_author_like: Option<RecordUri>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AppBskyFeedDefsThreadViewPost {
    pub post: AppBskyFeedDefsPostView,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<AppBskyFeedDefsThreadViewPostPropertyParent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replies: Option<Vec<AppBskyFeedDefsThreadViewPostPropertyRepliesArrayItem>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thread_context: Option<AppBskyFeedDefsThreadContext>,
}

