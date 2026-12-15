use std::{collections::HashSet, env, fmt::{Display, Formatter}, sync::Arc};

use anyhow::anyhow;
use axum::{Router, ServiceExt, http::StatusCode, response::{IntoResponse, Response}, routing::get};
use log::{LevelFilter, error, info};

use crate::{patterns::RecordUri, style::MAIN_STYLE};

mod utils;
mod style;
mod html;
mod patterns;
mod icons;
pub(crate) mod bsky;

#[derive(Debug)]
pub(crate) struct AppOrigin {
    port: u16,
    permitted_origins: HashSet<String>
}

#[derive(Debug)]
pub(crate) struct AtProtoDefaults {
    appview: String,
    default_feed: RecordUri
}

#[derive(Debug)]
pub(crate) struct AppState {
    origin: AppOrigin,
    atproto_defaults: AtProtoDefaults
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    env_logger::Builder::from_default_env()
        .filter_level(LevelFilter::Warn)
        .filter_module("scriptnt_blue", LevelFilter::Info)
        .format_timestamp(None)
        .init();

    let port = env::var_os("SCRIPTNT_PORT").unwrap_or("8632".to_owned().into()).to_str().ok_or_else(|| anyhow!("SCRIPTNT_PORT was not a string"))?.parse()?;
    let permitted_origins_list: Vec<String> = env::var_os("SCRIPTNT_PERMITTED_ORIGINS").unwrap_or(format!("http://localhost:{}", port).into()).to_str()
        .ok_or_else(|| anyhow!("SCRIPTNT_PERMITTED_ORIGINS was not a string"))?
        .split(',')
        .map(|s| s.to_owned())
        .collect();
    let permitted_origins: HashSet<String> = permitted_origins_list.iter().map(|s| s.clone()).collect();

    let preferred_origin = permitted_origins_list.first().ok_or(anyhow!("At least one permitted origin must be provided"))?;

    let mut state = AppState {
        origin: AppOrigin { port, permitted_origins },
        atproto_defaults: AtProtoDefaults {
            appview: env::var_os("SCRIPTNT_DEFAULT_APPVIEW").unwrap_or("https://api.bsky.app".to_owned().into()).to_str().ok_or_else(|| anyhow!("SCRIPTNT_DEFAULT_APPVIEW was not a string"))?.to_owned(),
            default_feed: RecordUri::try_from(env::var_os("SCRIPTNT_DEFAULT_FEED").unwrap_or("at://did:plc:z72i7hdynmk6r22z27h6tvur/app.bsky.feed.generator/whats-hot".to_owned().into()).to_str().ok_or_else(|| anyhow!("SCRIPTNT_DEFAULT_FEED was not a string"))?)?
        }
    };

    if state.atproto_defaults.appview.ends_with('/') {
        state.atproto_defaults.appview.pop();
    }

    let state = Arc::new(state);

    let app = Router::new()
        .route(&format!("/style-{}.css", MAIN_STYLE.short()), get(&MAIN_STYLE))
        .route("/", get(html::feed))
        .route("/profile/{author}/post/{rkey}", get(html::post))
        .with_state(state.clone());

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", state.origin.port)).await.unwrap();
    info!("Listening at {}", preferred_origin);
    axum::serve(listener, ServiceExt::<axum::extract::Request>::into_make_service(app)).await?;
    Ok(())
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
                error!("{}", e);
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            },
            Error::Status(s) => s.into_response(),
            Error::StatusWithInternalMessage(s, e) => {
                error!("{}", e);
                s.into_response()
            }
        }
    }
}
