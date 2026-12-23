use std::{collections::HashSet, env, fmt::{Display, Formatter}, str::FromStr, sync::Arc, time::Duration};

use anyhow::anyhow;
use axum::{Router, ServiceExt, http::StatusCode, response::{IntoResponse, Response}, routing::{get, post}};
use log::{LevelFilter, error, info, warn};
use rsky_identity::{IdResolver, types::IdentityResolverOpts};
use sqlx::{Pool, Sqlite, migrate, sqlite::{SqliteConnectOptions, SqlitePoolOptions}};
use tokio::{signal, task::AbortHandle};
use tower_sessions::{ExpiredDeletion, Expiry, SessionManagerLayer, cookie::{SameSite, time::SignedDuration}};
use tower_sessions_sqlx_store::SqliteStore;

use crate::{patterns::{FragmentDID, RecordUri}, style::MAIN_STYLE};

mod utils;
mod style;
mod html;
mod html_frames;
mod patterns;
mod icons;
mod session;
pub(crate) mod bsky;

#[derive(Debug)]
pub(crate) struct AppOrigin {
    port: u16,
    permitted_origins: HashSet<String>
}

#[derive(Debug)]
pub(crate) struct AtProtoDefaults {
    appview_endpoint: String,
    appview_did: FragmentDID,
    default_feed: RecordUri
}

#[derive(Debug)]
pub(crate) struct AppState {
    origin: AppOrigin,
    atproto_defaults: AtProtoDefaults,
    dev: bool,
    db: Pool<Sqlite>
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    env_logger::Builder::from_default_env()
        .filter_level(LevelFilter::Warn)
        .filter_module("scriptnt_blue", LevelFilter::Info)
        .format_timestamp(None)
        .init();

    let db_url = "sqlite://main.db";
    let sqlite_pool = SqlitePoolOptions::new()
        .max_connections(20)
        .idle_timeout(Duration::from_secs(60))
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(
            SqliteConnectOptions::from_str(db_url)
                .unwrap()
                .create_if_missing(true)
                .foreign_keys(true)
                .journal_mode(sqlx::sqlite::SqliteJournalMode::Delete),
        )
        .await?;
    migrate!("./migrations").run(&sqlite_pool).await?;

    let session_store = SqliteStore::new(sqlite_pool.clone());
    session_store.migrate().await?;

    let dev = if let Some(dev) = env::var_os("DEVELOPMENT") && dev == "TRUE" {
        warn!("scriptnt is running in development mode. This is not meant to be used outside of testing!");
        true
    } else {
        false
    };

    let port = env::var_os("SCRIPTNT_PORT").unwrap_or("8632".to_owned().into()).to_str().ok_or_else(|| anyhow!("SCRIPTNT_PORT was not a string"))?.parse()?;
    let permitted_origins_list = env::var_os("SCRIPTNT_PERMITTED_ORIGINS");
    let permitted_origins_list: Vec<String> = if dev {
        permitted_origins_list.unwrap_or(format!("http://127.0.0.1:{}", port).into())
    } else {
        permitted_origins_list.ok_or_else(|| anyhow!("SCRIPTNT_PERMITTED_ORIGINS not provided"))?
    }.to_str()
        .ok_or_else(|| anyhow!("SCRIPTNT_PERMITTED_ORIGINS was not a string"))?
        .split(',')
        .map(|s| s.to_owned())
        .collect();
    let permitted_origins: HashSet<String> = permitted_origins_list.iter().map(|s| s.clone()).collect();

    let preferred_origin = permitted_origins_list.first().ok_or(anyhow!("At least one permitted origin must be provided"))?;

    let appview_service: FragmentDID = FragmentDID::try_from(env::var_os("SCRIPTNT_DEFAULT_APPVIEW").unwrap_or("did:web:api.bsky.app#bsky_appview".to_owned().into()).to_str().ok_or_else(|| anyhow!("SCRIPTNT_DEFAULT_APPVIEW was not a string"))?)?;
    // TODO: share resolver?
    let resolver = IdResolver::new(IdentityResolverOpts {
        plc_url: None,
        did_cache: None,
        timeout: None,
        backup_nameservers: None,
    });
    let did_doc = resolver.did.resolve_no_cache(&appview_service.did.did).await?
        .ok_or_else(|| anyhow!("Could not resolve did for service: {}", appview_service))?;
    let service_endpoint = did_doc.service.unwrap_or(vec![])
        .into_iter()
        .find(|s| s.id == format!("#{}", appview_service.fragment))
        .map(|s| s.service_endpoint)
        .ok_or_else(|| anyhow!("No service with requested fragment: {}", appview_service))?;
    let mut state = AppState {
        origin: AppOrigin { port, permitted_origins },
        atproto_defaults: AtProtoDefaults {
            appview_did: appview_service,
            appview_endpoint: service_endpoint,
            default_feed: RecordUri::try_from(env::var_os("SCRIPTNT_DEFAULT_FEED").unwrap_or("at://did:plc:z72i7hdynmk6r22z27h6tvur/app.bsky.feed.generator/whats-hot".to_owned().into()).to_str().ok_or_else(|| anyhow!("SCRIPTNT_DEFAULT_FEED was not a string"))?)?
        },
        dev: dev,
        db: sqlite_pool
    };

    if state.atproto_defaults.appview_endpoint.ends_with('/') {
        state.atproto_defaults.appview_endpoint.pop();
    }

    let deletion_task = tokio::task::spawn(
        session_store
            .clone()
            .continuously_delete_expired(tokio::time::Duration::from_secs(60)),
    );

    let session_layer = SessionManagerLayer::new(session_store)
        .with_secure(!dev) // Allow insecure only in development
        .with_same_site(SameSite::Lax) // This means that nothing "dangerous" should happen behind GETs. This is necessary for oauth flows to work somewhat sensibly
        .with_expiry(Expiry::OnInactivity(SignedDuration::days(14)));

    let state = Arc::new(state);

    let app = Router::new()
        .route(&format!("/style-{}.css", MAIN_STYLE.short()), get(&MAIN_STYLE))
        .route("/", get(html::feed))
        .route("/profile/{author}/post/{rkey}", get(html::post))
        .route("/auth", get(session::authorize))
        .route("/auth/callback", get(session::callback))
        .route("/auth/logout", get(session::logout))

        .route("/component/like", post(html_frames::post_like_count))

        .layer(session_layer)
        .with_state(state.clone());

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", state.origin.port)).await.unwrap();
    info!("Listening at {}", preferred_origin);
    axum::serve(listener, ServiceExt::<axum::extract::Request>::into_make_service(app))
        .with_graceful_shutdown(shutdown_signal(deletion_task.abort_handle()))
        .await?;

    deletion_task.await??;

    Ok(())
}

async fn shutdown_signal(deletion_task_abort_handle: AbortHandle) {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => { deletion_task_abort_handle.abort() },
        _ = terminate => { deletion_task_abort_handle.abort() },
    }
}

#[derive(Debug)]
pub(crate) enum Error {
    Simple(anyhow::Error),
    Status(StatusCode),
    StatusWithInternalMessage(StatusCode, anyhow::Error)
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self {
            Error::Simple(e) => std::fmt::Display::fmt(e, f),
            Error::Status(s) => std::fmt::Display::fmt(s, f),
            Error::StatusWithInternalMessage(s, e) => write!(f, "{}: {}", s, e)
        }
    }
}

impl<T> From<T> for Error
where
    T: Into<anyhow::Error>,
{
    fn from(t: T) -> Self {
        Error::Simple(t.into())
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        match self {
            Error::Simple(e) => {
                error!("{:#}", e);
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            },
            Error::Status(s) => s.into_response(),
            Error::StatusWithInternalMessage(s, e) => {
                error!("{:#}", e);
                s.into_response()
            }
        }
    }
}
