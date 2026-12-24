use std::sync::Arc;

use anyhow::anyhow;
use axum::{Form, extract::{State}, response::{Html, IntoResponse}};
use format_num::format_num;
use jiff::Timestamp;
use maud::{DOCTYPE, html};
use serde::{Deserialize, Serialize};
use tower_sessions::Session;

use crate::{AppState, Error, bsky::{self, PostComAtprotoRepoCreateRecord200, PostComAtprotoRepoCreateRecordBody, PostComAtprotoRepoDeleteRecord200, PostComAtprotoRepoDeleteRecordBody}, icons, patterns::{AtIdentifier, CID, NSID, RecordUri}, session::{AppView, DPoPClient, ResponseExt, authed_did}, style::MAIN_STYLE};

#[derive(Deserialize, Serialize, Debug)]
pub struct Like {
    uri: RecordUri,
    cid: CID
}

#[axum::debug_handler]
pub async fn post_like_count(session: Session, client: DPoPClient, _: State<Arc<AppState>>, Form(query): Form<Like>) -> Result<impl IntoResponse, Error> {
    // Not worrying about sendInteractions for now
    let view: bsky::GetAppBskyFeedGetPosts200 = client.xrpc_query(&format!(
        "/xrpc/app.bsky.feed.getPosts?{}",
        serde_html_form::to_string(&bsky::GetAppBskyFeedGetPostsParameters {
            uris: vec![query.uri.clone()]
        })?
    ), AppView::Default).await?.send().await?.promote_status_err()?.json().await?;

    let post = view.posts.get(0).ok_or_else(|| anyhow!("Attempted to toggle like on non-existent post!"))?;
    let mut likes = post.like_count.unwrap_or(0);
    let mut i_like = false;

    match (post.viewer.as_ref(), authed_did(&session).await?) {
        (Some(viewer), Some(did)) => {
            match viewer.like {
                Some(ref uri) => {
                    let _: PostComAtprotoRepoDeleteRecord200 = client.xrpc_procedure("/xrpc/com.atproto.repo.deleteRecord", AppView::None).await?.json(&PostComAtprotoRepoDeleteRecordBody {
                        collection: NSID { nsid: "app.bsky.feed.like".to_owned() },
                        repo: AtIdentifier::DID(did),
                        rkey: uri.clone().rkey,
                        swap_commit: None,
                        swap_record: None
                    }).send().await?.promote_status_err()?.json().await?;
                    if likes > 0 {
                        likes -= 1;
                    }
                    i_like = false;
                },
                None => {
                    let _: PostComAtprotoRepoCreateRecord200 = client.xrpc_procedure("/xrpc/com.atproto.repo.createRecord", AppView::None).await?.json(&PostComAtprotoRepoCreateRecordBody {
                        collection: NSID { nsid: "app.bsky.feed.like".to_owned() },
                        repo: AtIdentifier::DID(did),
                        record: serde_json::to_value(bsky::Record::AppBskyFeedLike(bsky::AppBskyFeedLike {
                            created_at: Timestamp::now(),
                            subject: bsky::StrongRef {
                                uri: query.uri,
                                cid: query.cid
                            }
                        }))?,
                        rkey: None,
                        swap_commit: None,
                        validate: Some(true)
                    }).send().await?.promote_status_err()?.json().await?;

                    likes += 1;
                    i_like = true;
                }
            }
        },
        _ => {}
    }

    Ok(Html(html! {
        (DOCTYPE)
        html lang="en" .embedded-frame {
            head {
                meta charset="utf-8";
                link rel="stylesheet" href=(format!("/style-{}.css", MAIN_STYLE.short()));
            }
            body {
                @if i_like {
                    span .interaction-liked {
                        (&icons::HEART_FILLED)
                        @if likes != 0 {
                            (format!(" {}", format_num!(".2s", likes as f64)))
                        }
                    }
                } @else {
                    span .interaction-none {
                        (&icons::HEART_HOLLOW)
                        @if likes != 0 {
                            (format!(" {}", format_num!(".2s", likes as f64)))
                        }
                    }
                }
            }
        }
    }.into_string()))
}
