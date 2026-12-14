use std::str::from_utf8_unchecked;

use axum::{http::{HeaderValue, header::CONTENT_TYPE}, response::{IntoResponse, Response}};
use const_base::{ArrayStr, Config};
use sha2_const::{Sha384};

#[derive(Debug)]
pub(crate) struct Stylesheet<'a> {
    pub(crate) contents: & 'a str,
    short: [u8; 8]
}

impl <'a> Stylesheet<'a> {
    pub(crate) fn short(&self) -> &str {
        unsafe {
            // Allowed because it was checked on creation
            from_utf8_unchecked(&self.short)
        }
    }
}

impl IntoResponse for &Stylesheet<'_> {
    fn into_response(self) -> axum::response::Response {
        let mut r = Response::new(self.contents.to_owned().into());
        r.headers_mut().insert(CONTENT_TYPE, HeaderValue::from_static("text/css"));
        r
    }
}

pub(crate) const fn style<'a>(contents: & 'a str) -> Stylesheet<'a> {
    let hash: &[u8; 48] = &Sha384::new().update(contents.as_bytes()).finalize();
    let hash_part: &[u8] = hash.split_at(6).0;
    let encoded: ArrayStr<8> = const_base::WrongOutputLength::unwrap(const_base::encode(
            hash_part,
            Config::B64_URL_SAFE
        ));
    Stylesheet {
        contents,
        short: encoded.into_array()
    }
}

pub(crate) static MAIN_STYLE: Stylesheet<'static> = style(include_str!("style.css"));
