use std::{collections::BTreeMap, sync::Arc};

use axum::{extract::{OriginalUri, Path, Query, State}, response::Html};
use format_num::format_num;
use http::Uri;
use icu::locale::{Locale};
use jiff::{Timestamp, Unit, tz::{Offset, TimeZone}};
use maud::{DOCTYPE, Html as PreEscaped, html};
use serde::{Deserialize, Serialize};
use tower_sessions::Session;
use url::Url;

use crate::{AppState, Error, bsky::{self, HasLexicon}, icons, patterns::{DID, RecordUri, TID}, session::{AuthRequest, DPoPClient, LogOutRequest, authed_did}, style::MAIN_STYLE, utils::{Origin, format_duration}};

#[derive(Debug, Clone)]
pub(crate) struct PostFacade {
    author_display_name: String,
    author_handle: String,
    author_did: String,
    author_avatar: Option<Url>,
    post_content: String,
    post_rkey: String,
    post_date: Timestamp,
    like_count: u32,
    quote_count: u32,
    repost_count: u32,
    reply_count: u32
}

pub fn facade(post: bsky::PostView) -> Option<PostFacade> {
    match post.record {
        bsky::Record::AppBskyFeedPost(r) => Some(PostFacade {
            author_did: post.author.did.did,
            author_display_name: post.author.display_name.and_then(|s| if s.trim().is_empty() {
                None
            } else {
                Some(s.trim().to_owned())
            }).unwrap_or_else(|| post.author.handle.handle.clone()),
            author_handle: post.author.handle.handle,
            author_avatar: post.author.avatar,
            post_content: r.text,
            post_date: post.indexed_at,
            post_rkey: post.uri.rkey.rkey,
            like_count: post.like_count.unwrap_or_default(),
            quote_count: post.quote_count.unwrap_or_default(),
            repost_count: post.repost_count.unwrap_or_default(),
            reply_count: post.reply_count.unwrap_or_default(),
        }),
        _ => None
    }
}

pub async fn posts(origin: &Origin, posts: Vec<PostFacade>) -> Result<PreEscaped, Error> {
    let now = Timestamp::now();

    let root_uri = format!("{}://{}", origin.proto, origin.host);

    // TODO: make other locales work!
    let locale: Locale = "en".parse()?;
    let timezone = TimeZone::fixed(Offset::constant(-5));

    let now_civil = timezone.to_zoned_datetime(timezone.to_datetime(now))?;

    Ok(html! {
        // Should use u-like-of and u-repost-of as necessary
        .posts {
            @for post in posts {
                .post .h-entry {
                    a .post-permalink-overlay .u-url href=(format!("{}/profile/{}/post/{}", root_uri, post.author_did, post.post_rkey)) {}
                    a .hidden .u-uri href=(format!("at://{}/app.bsky.feed.post/{}", post.author_did, post.post_rkey)) {}
                    .post-header {
                        a .post-author .post-author-link .p-author .h-card .u-url href=(format!("{}/profile/{}", root_uri, post.author_did)) {
                            @if let Some(uri) = post.author_avatar {
                                img .post-author-avatar .u-logo width="42px" height="42px" src=(uri);
                            }
                            span .post-header-element .post-author-name .p-name {
                                (post.author_display_name)
                            }
                            span .post-header-element .post-author-handle { (format!("@{}", post.author_handle)) }
                            a .hidden .u-uri href=(format!("at://{}", post.author_did)) {}
                        }
                        span .post-header-element { "\u{00b7}" }
                        span .post-header-element .post-time .dt-published time datetime=(post.post_date.to_string()) {
                            // TODO: this needs to localize
                            ({
                                let date_civil = timezone.to_zoned_datetime(timezone.to_datetime(post.post_date))?;
                                let diff = date_civil.until((Unit::Year, &now_civil))?;
                                let diff = if diff.is_negative() {
                                    Default::default()
                                } else {
                                    diff.to_duration(&date_civil)?.unsigned_abs()
                                };
                                format_duration(&locale, diff)
                            })
                        }
                    }
                    .post-content .e-content {
                        p .post-content-text {
                            (post.post_content)
                        }
                    }
                    .post-interactions {
                        span {
                            (&icons::COMMENT)
                            @if post.reply_count != 0 {
                                (format!(" {}", format_num!(".2s", post.reply_count)))
                            }
                        }
                        span {
                            (&icons::BOOST)
                            @if post.repost_count != 0 {
                                (format!(" {}", format_num!(".2s", post.repost_count)))
                            }
                        }
                        span {
                            (&icons::HEART_HOLLOW)
                            @if post.like_count != 0 {
                                (format!(" {}", format_num!(".2s", post.like_count)))
                            }
                        }
                    }
                }
            }
        }
    })
}

#[derive(Deserialize, Serialize, Debug)]
pub(crate) struct ShowFeed {
    cursor: Option<String>,
    feed: Option<RecordUri>
}

#[derive(Debug, Serialize)]
struct XrpcGetFeed {
    limit: Option<u32>,
    cursor: Option<String>,
    feed: RecordUri
}

const DEFAULT_PAGE_LIMIT: u32 = 30;

#[axum::debug_handler]
pub async fn feed(origin: Origin, client: DPoPClient, state: State<Arc<AppState>>, Query(query): Query<ShowFeed>, OriginalUri(uri): OriginalUri, session: Session) -> Result<Html<String>, Error> {
    let feed = query.feed.as_ref().unwrap_or(&state.atproto_defaults.default_feed);

    let result: bsky::AppBskyFeedGetFeed = serde_json::from_slice(&client.xrpc_query("/xrpc/app.bsky.feed.getFeed").await?.query(&XrpcGetFeed {
        feed: feed.to_owned(),
        cursor: query.cursor,
        limit: Some(DEFAULT_PAGE_LIMIT)
    }).send().await?.error_for_status()?.bytes().await?)?;

    let mut post_list = vec![];
    for post in result.feed {
        match facade(post.post) {
            Some(facade) => post_list.push(facade),
            _ => {}
        }
    }

    let root_uri = format!("{}://{}", origin.proto, origin.host);

    Ok(page(client, &origin, html! {
        (posts(&origin, post_list).await?)
        a .feed-more .own-row-center .simple-button href=(format!("{}?{}", root_uri, serde_urlencoded::to_string(ShowFeed {
            feed: Some(feed.clone()),
            cursor: result.cursor
        })?)) { "Load more" }
    }, uri, session).await?)
}

const DEFAULT_COMMENT_DEPTH: u32 = 5;
const DEFAULT_PARENT_HEIGHT: u32 = 5;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct XrpcGetPostThread {
    uri: RecordUri,
    depth: Option<u32>,
    parent_height: Option<u32>
}

#[axum::debug_handler]
pub async fn post(origin: Origin, client: DPoPClient, _: State<Arc<AppState>>, Path((author, rkey)): Path<(DID, TID)>, OriginalUri(uri): OriginalUri, session: Session) -> Result<Html<String>, Error> {
    // TODO: handle handles

    let result: bsky::AppBskyFeedGetPostThread = serde_json::from_slice(&client.xrpc_query("/xrpc/app.bsky.feed.getPostThread").await?
        .query(&XrpcGetPostThread {
            depth: Some(DEFAULT_COMMENT_DEPTH),
            parent_height: Some(DEFAULT_PARENT_HEIGHT),
            uri: RecordUri {
                did: author,
                collection: bsky::AppBskyFeedPost::nsid(),
                rkey: rkey.into()
            }
        }).send().await?.error_for_status()?.bytes().await?
    )?;

    let mut post_list = vec![];
    match result.thread {
        bsky::PostEntry::ThreadViewPost(thread_view_post) => {
            match facade(thread_view_post.post) {
                Some(f) => post_list.push(f),
                _ => {}
            }
        },
        _ => {} // TODO: error handling
    } // TODO: rest of thread

    Ok(page(client, &origin, html! {
        (posts(&origin, post_list).await?)
    }, uri, session).await?)
}

#[derive(Debug, Serialize)]
struct XrpcGetProfile {
    actor: String,
}

pub async fn page(client: DPoPClient, origin: &Origin, content: PreEscaped, original_uri: Uri, session: Session) -> Result<Html<String>, Error> {
    Ok(Html(html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                link rel="stylesheet" href=(format!("/style-{}.css", MAIN_STYLE.short()));
            }
            body {
                header .before-view {
                    .auth-status-view {
                        @if let Some(did) = authed_did(&session).await? {
                            {({
                                let result: bsky::AppBskyActorGetProfile = serde_json::from_slice(&client.xrpc_query("/xrpc/app.bsky.actor.getProfile").await?.query(&XrpcGetProfile {
                                    actor: did.did
                                }).send().await?.error_for_status()?.bytes().await?)?;
                                // TODO: profile image
                                html! {
                                    @if let Some(uri) = result.0.avatar {
                                        img src=(uri);
                                    }
                                    span .myself .shrink-when-necessary { (result.0.display_name.unwrap_or(result.0.handle.handle)) }
                                }
                            })}
                            .spacer {}
                            a .simple-button href=(format!("{}://{}/auth/logout?{}", origin.proto, origin.host, serde_urlencoded::to_string(LogOutRequest {
                                from: Some(original_uri.path_and_query().map(|p| p.as_str()).unwrap_or_else(|| original_uri.path()).to_owned())
                            })?)) {
                                "Sign out"
                            }
                        } @else {
                            .spacer {}
                            button .simple-button command="show-modal" commandfor="sign-in-modal" {
                                "Sign in"
                            }
                            dialog id="sign-in-modal" {
                                form action=(
                                    format!("{}://{}/auth", origin.proto, origin.host)
                                ) method="GET" {
                                    .flex-col {
                                        .input-bar {
                                            span .accent { "@" }
                                            input type="text" name="auth_as" placeholder="Account handle" required;
                                        }
                                        input type="hidden" name="from" value=(original_uri.path_and_query().map(|p| p.as_str()).unwrap_or_else(|| original_uri.path()).to_owned());
                                        button .fullwidth .simple-button type="submit"  {
                                            "Sign in"
                                        }
                                        button .fullwidth .simple-minor-button type="button" command="close" commandfor="sign-in-modal" {
                                            "Cancel"
                                        }
                                    }
                                }
                            }
                        }
                    }
                    .spacer {}
                }
                main .main-view {
                    (content)
                }
                footer .after-view {}
            }
        }
    }.into_string()))
}
