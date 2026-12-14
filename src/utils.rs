use std::{sync::{Arc}, time::Duration};

use anyhow::anyhow;
use axum::{extract::FromRequestParts, http::{StatusCode, header::{FORWARDED, HOST}}};

use icu::{locale::Locale};

use crate::{AppState, Error};

#[derive(Debug)]
pub(crate) struct Origin {
    pub(crate) proto: String,
    pub(crate) host: String
}

impl FromRequestParts<Arc<AppState>> for Origin {
    type Rejection = Error;

    fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &Arc<AppState>,
    ) -> impl Future<Output = Result<Self, Self::Rejection>> + Send {
        async move {
            let host = match parts.headers.get(FORWARDED) {
                Some(forwarded) => forwarded.to_str()?.split(',').map(|p| p.split_once('=')).find_map(|p| match p {
                        Some(("host", val)) => Some(val),
                        _ => None
                    }),
                None => match parts.headers.get("X-Forwarded-Host") {
                    Some(host) => Some(host.to_str()?),
                    None => match parts.headers.get(HOST) {
                        Some(host) => Some(host.to_str()?),
                        None => parts.uri.host()
                    }
                }
            }.ok_or_else(|| Error::StatusWithInternalMessage(StatusCode::BAD_REQUEST, anyhow!(
                "Could not find host for request: {}, Forwarded={:?}, X-Forwarded-Host={:?}, Host={:?}",
                parts.uri,
                parts.headers.get(FORWARDED),
                parts.headers.get("X-Forwarded-Host"),
                parts.headers.get(HOST)
            )))?;

            let proto = match parts.headers.get(FORWARDED) {
                Some(forwarded) => forwarded.to_str()?.split(',').map(|p| p.split_once('=')).find_map(|p| match p {
                        Some(("proto", val)) => Some(val),
                        _ => None
                    }),
                None => match parts.headers.get("X-Forwarded-Proto") {
                    Some(host) => Some(host.to_str()?),
                    None => parts.uri.scheme_str()
                }
            }.unwrap_or("http");

            let origin_string = format!("{}://{}", proto, host);

            if !state.origin.permitted_origins.contains(&origin_string) {
                return Err(Error::StatusWithInternalMessage(StatusCode::BAD_REQUEST, anyhow!("Unpermitted origin: {}", origin_string)))
            }

            Ok(Origin {
                host: host.to_owned(),
                proto: proto.to_owned()
            })
        }
    }
}

pub(crate) fn format_duration(locale: &Locale, duration: Duration) -> String {
    let lang = timeago::languages::from_isolang(
        isolang::Language::from_locale(&locale.to_string()).unwrap_or(isolang::Language::Eng)
    ).unwrap_or_else(|| timeago::languages::boxup(timeago::English));

    return timeago::Formatter::with_language(lang).convert(duration)
}
