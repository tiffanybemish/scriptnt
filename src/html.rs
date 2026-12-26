use std::{iter::repeat_with, sync::Arc};

use axum::{extract::{OriginalUri, Path, Query, State}, response::Html};
use format_num::format_num;
use http::Uri;
use icu::locale::{Locale};
use jiff::{Timestamp, Unit, tz::{Offset, TimeZone}};
use maud::{DOCTYPE, Html as PreEscaped, html};
use serde::{Deserialize, Serialize};
use tower_sessions::Session;

use crate::{AppState, Error, bsky, icons, patterns::{AtIdentifier, DID, NSID, RecordUri, TID}, session::{AppView, DPoPClient, LogOutRequest, ResponseExt, authed_did}, style::MAIN_STYLE, utils::{Origin, format_duration}};

pub struct PostFacade {
    view: bsky::AppBskyFeedDefsPostView,
    replying_to: Option<bsky::AppBskyFeedDefsPostView>,
    quoted_by: Option<bsky::AppBskyActorDefsProfileViewBasic>,
    pinned: bool,
    grandparent: bool,
    children: Vec<PostFacade>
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
            @for facade in posts {
                @let post = facade.view;
                @if let bsky::Record::AppBskyFeedPost(record) = serde_json::from_value::<bsky::Record>(post.record)? {
                    @let insecure_id = id_specifier();
                    .post .h-entry {
                        a .post-permalink-overlay .u-url href=(format!("{}/profile/{}/post/{}", root_uri, post.author.did, post.uri.rkey)) {}
                        a .hidden .u-uri href=(post.uri.to_string()) {}
                        @if facade.pinned {
                            .post-extra {
                                div .minor-text {
                                    div .post-extra-icon {
                                        (&icons::PINNED)
                                    }
                                    div .post-extra-content { "pinned" }
                                }
                            }
                        } @else if let Some(reposted) = facade.quoted_by {
                            .post-extra {
                                a .post-extra-link href=(format!("{}/profile/{}", root_uri, reposted.did)) {
                                    div .minor-text {
                                        div .post-extra-icon {
                                            (&icons::BOOST)
                                        }
                                        div .post-extra-content {
                                            (format!("{} reposted", (reposted.display_name.and_then(|s| if s.trim().is_empty() {
                                                None
                                            } else {
                                                Some(s.trim().to_owned())
                                            }).unwrap_or_else(|| format!("@{}", reposted.handle.handle)))))
                                        }
                                    }
                                }
                            }
                        }
                        .post-header {
                            a .post-author .post-author-link .p-author .h-card .u-url href=(format!("{}/profile/{}", root_uri, post.author.did)) {
                                @if let Some(uri) = post.author.avatar {
                                    img .post-author-avatar .u-logo width="42px" height="42px" src=(uri);
                                }
                                span .post-header-element .post-author-name .p-name {
                                    (post.author.display_name.and_then(|s| if s.trim().is_empty() {
                                        None
                                    } else {
                                        Some(s.trim().to_owned())
                                    }).unwrap_or_else(|| post.author.handle.handle.clone()))
                                }
                                span .post-header-element .post-author-handle { (format!("@{}", post.author.handle)) }
                                a .hidden .u-uri href=(format!("at://{}", post.author.did)) {}
                            }
                            span .post-header-element { "\u{00b7}" }
                            span .post-header-element .post-time .dt-published time datetime=(post.indexed_at.to_string()) {
                                // TODO: this needs to localize
                                ({
                                    let date_civil = timezone.to_zoned_datetime(timezone.to_datetime(post.indexed_at))?;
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
                        @if let Some(replying) = facade.replying_to {
                            .post-extra {
                                .post-extra-content {
                                    a .post-extra-link href=(format!("{}/profile/{}/post/{}", root_uri, replying.author.did, replying.uri.rkey)) {
                                        div .minor-text {
                                            div .post-extra-content {
                                                (format!("replying to {}", (replying.author.display_name.and_then(|s| if s.trim().is_empty() {
                                                    None
                                                } else {
                                                    Some(s.trim().to_owned())
                                                }).unwrap_or_else(|| format!("@{}", replying.author.handle.handle)))))
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        .post-content .e-content {
                            p .post-content-text {
                                (record.text)
                            }
                        }
                        // TODO: render boring background images behind these iframes (without numbers) for while the page is loading
                        .post-interactions {
                            iframe .interaction-frame loading="lazy" name=(format!("{}-comments-frame", insecure_id)) srcdoc=(html! {
                                (DOCTYPE)
                                html lang="en" .embedded-frame {
                                    head {
                                        meta charset="utf-8";
                                        link rel="stylesheet" href=(format!("/style-{}.css", MAIN_STYLE.short()));
                                    }
                                    body {
                                        span .interaction-none {
                                            @let reply_count = post.reply_count.unwrap_or(0);
                                            (&icons::COMMENT)
                                            @if reply_count != 0 {
                                                (format!(" {}", format_num!(".2s", reply_count as f64)))
                                            }
                                        }
                                    }
                                }
                            }.into_string()) {}
                            iframe .interaction-frame loading="lazy" name=(format!("{}-reposts-frame", insecure_id)) srcdoc=(html! {
                                (DOCTYPE)
                                html lang="en" .embedded-frame {
                                    head {
                                        meta charset="utf-8";
                                        link rel="stylesheet" href=(format!("/style-{}.css", MAIN_STYLE.short()));
                                    }
                                    body {
                                        @let repost_count = post.repost_count.unwrap_or(0);
                                        @if post.viewer.as_ref().map(|v| v.repost != None).unwrap_or(false) {
                                            span .interaction-boosted {
                                                (&icons::BOOST)
                                                @if repost_count != 0 {
                                                    (format!(" {}", format_num!(".2s", repost_count as f64)))
                                                }
                                            }
                                        } @else {
                                            span .interaction-none {
                                                (&icons::BOOST)
                                                @if repost_count != 0 {
                                                    (format!(" {}", format_num!(".2s", repost_count as f64)))
                                                }
                                            }
                                        }
                                    }
                                }
                            }.into_string()) {}
                            div .stack-stuff {
                                iframe .interaction-frame loading="lazy" name=(format!("{}-likes-frame", insecure_id)) srcdoc=(html! {
                                    (DOCTYPE)
                                    html lang="en" .embedded-frame {
                                        head {
                                            meta charset="utf-8";
                                            link rel="stylesheet" href=(format!("/style-{}.css", MAIN_STYLE.short()));
                                        }
                                        body {
                                            @let like_count = post.like_count.unwrap_or(0);
                                            @if post.viewer.as_ref().map(|v| v.like != None).unwrap_or(false) {
                                                span .interaction-liked {
                                                    (&icons::HEART_FILLED)
                                                    @if like_count != 0 {
                                                        (format!(" {}", format_num!(".2s", like_count as f64)))
                                                    }
                                                }
                                            } @else {
                                                span .interaction-none {
                                                    (&icons::HEART_HOLLOW)
                                                    @if like_count != 0 {
                                                        (format!(" {}", format_num!(".2s", like_count as f64)))
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }.into_string()) {}
                                .stack-primary-buttons {
                                    form method="POST" action=(format!("{}://{}/component/like", origin.proto, origin.host)) target=(format!("{}-likes-frame", insecure_id)) {
                                        input type="hidden" name="uri" value=(post.uri);
                                        input type="hidden" name="cid" value=(post.cid);
                                        button type="submit" { (&icons::HEART_HOLLOW) }
                                    }
                                    div {} // spacer, for now (will become "see who liked")
                                }
                            }
                        }
                    }
                }
            }
        }
    })
}

fn id_specifier() -> String {
    repeat_with(fastrand::alphanumeric).take(16).collect()
}

#[derive(Deserialize, Serialize, Debug)]
pub(crate) struct ShowFeed {
    cursor: Option<String>,
    feed: Option<RecordUri>
}

const DEFAULT_PAGE_LIMIT: u64 = 30;

#[axum::debug_handler]
pub async fn feed(origin: Origin, client: DPoPClient, state: State<Arc<AppState>>, Query(query): Query<ShowFeed>, OriginalUri(uri): OriginalUri, session: Session) -> Result<Html<String>, Error> {
    let feed = query.feed.as_ref().unwrap_or(&state.atproto_defaults.default_feed);

    let result: bsky::AppBskyFeedGetFeedOutput = serde_json::from_slice(&client.xrpc_query("/xrpc/app.bsky.feed.getFeed", AppView::Default).await?.query(&bsky::AppBskyFeedGetFeedParameters {
        feed: feed.to_owned(),
        cursor: query.cursor,
        limit: Some(DEFAULT_PAGE_LIMIT)
    }).send().await?.promote_status_err()?.bytes().await?)?;

    let post_list: Vec<_> = result.feed.into_iter().map(|p| {
        let (quoted_by, pinned) = match p.reason {
            Some(bsky::AppBskyFeedDefsFeedViewPostPropertyReason::ReasonRepost(repost)) => (Some(repost.by), false),
            Some(bsky::AppBskyFeedDefsFeedViewPostPropertyReason::ReasonPin(_)) => (None, true),
            _ => (None, false)
        };
        PostFacade {
            view: p.post,
            replying_to: p.reply.and_then(|r| match r.parent {
                bsky::AppBskyFeedDefsReplyRefPropertyParent::PostView(v) => Some(*v),
                _ => None
            }),
            quoted_by, pinned,
            grandparent: false,
            children: vec![]
        }
    }).collect();

    let root_uri = format!("{}://{}", origin.proto, origin.host);

    Ok(page(client, &origin, html! {
        (posts(&origin, post_list).await?)
        a .feed-more .own-row-center .simple-button href=(format!("{}?{}", root_uri, serde_html_form::to_string(ShowFeed {
            feed: Some(feed.clone()),
            cursor: result.cursor
        })?)) { "Load more" }
    }, uri, session).await?)
}

const DEFAULT_COMMENT_DEPTH: u64 = 5;
const DEFAULT_PARENT_HEIGHT: u64 = 5;

#[axum::debug_handler]
pub async fn post(origin: Origin, client: DPoPClient, _: State<Arc<AppState>>, Path((author, rkey)): Path<(DID, TID)>, OriginalUri(uri): OriginalUri, session: Session) -> Result<Html<String>, Error> {
    // TODO: handle handles

    let result: bsky::AppBskyFeedGetPostThreadOutput = serde_json::from_slice(&client.xrpc_query("/xrpc/app.bsky.feed.getPostThread", AppView::Default).await?
        .query(&bsky::AppBskyFeedGetPostThreadParameters {
            depth: Some(DEFAULT_COMMENT_DEPTH),
            parent_height: Some(DEFAULT_PARENT_HEIGHT),
            uri: RecordUri {
                did: author,
                collection: NSID { nsid: "app.bsky.feed.post".to_owned() },
                rkey: rkey.into()
            }
        }).send().await?.promote_status_err()?.bytes().await?
    )?;

    let mut post_list = vec![];
    match result.thread {
        bsky::AppBskyFeedGetPostThreadOutputPropertyThread::ThreadViewPost(thread_view_post) => {
            post_list.push(PostFacade {
                view: thread_view_post.post,
                replying_to: None,
                quoted_by: None,
                pinned: false,
                grandparent: false,
                children: vec![]
            });
        },
        _ => {} // TODO: error handling
    } // TODO: rest of thread

    Ok(page(client, &origin, html! {
        (posts(&origin, post_list).await?)
    }, uri, session).await?)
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
                    h1 .grow-logo {
                        "scriptnt" span .accent { ".blue" }
                    }
                    .auth-status-view {
                        @if let Some(did) = authed_did(&session).await? {
                            {({
                                let result: bsky::AppBskyActorGetProfileOutput = serde_json::from_slice(&client.xrpc_query("/xrpc/app.bsky.actor.getProfile", AppView::Default).await?.query(&bsky::AppBskyActorGetProfileParameters {
                                    actor: AtIdentifier::DID(did)
                                }).send().await?.promote_status_err()?.bytes().await?)?;
                                // TODO: profile image
                                html! {
                                    @if let Some(uri) = result.0.avatar {
                                        img src=(uri);
                                    }
                                    span .myself .shrink-when-necessary { (result.0.display_name.unwrap_or(result.0.handle.handle)) }
                                }
                            })}
                            .spacer {}
                            a .simple-button href=(format!("{}://{}/auth/logout?{}", origin.proto, origin.host, serde_html_form::to_string(LogOutRequest {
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
                    noscript .before-view-aside {
                        "You have JavaScript disabled, and everything works the same!"
                    }
                }
                main .main-view {
                    (content)
                }
                footer .after-view {}
            }
        }
    }.into_string()))
}
