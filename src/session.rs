use std::{collections::{BTreeMap, HashMap}, fmt::Display, pin::Pin, sync::Arc, time::Duration};

use anyhow::anyhow;
use axum::{Json, debug_handler, extract::{FromRequestParts, Query, State}, response::{IntoResponse, Redirect}};
use http::{HeaderMap, HeaderName, HeaderValue, Method, Version, header::{AUTHORIZATION, WWW_AUTHENTICATE}};
use oauth_dpop::DpopKey;
use oauth2::{AccessToken, AsyncHttpClient, AuthUrl, AuthorizationCode, ClientId, CsrfToken, ExtraTokenFields, HttpRequest, HttpResponse, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, RefreshToken, RevocationUrl, TokenResponse, TokenUrl};
use reqwest::{Body, Client, IntoUrl, Request, RequestBuilder, Response, StatusCode};
use rsky_identity::{IdResolver, types::IdentityResolverOpts};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use tokio::sync::OnceCell;
use tower_sessions::Session;
use url::Url;

use crate::{AppState, Error, patterns::{DID, FragmentDID}, utils::Origin};

const ACCESS_TOKEN_KEY: &str = "access";
const REFRESH_TOKEN_KEY: &str = "refresh";
const PKCE_VERIFIER_KEY: &str = "pkce";
const CSRF_TOKEN_KEY: &str = "csrf_token";
const PDS_KEY: &str = "pds";
const DPOP_NONCE_KEY: &str = "dpop_nonce";
const PREVIOUS_PATH_KEY: &str = "previous_path";
const USER_DID_KEY: &str = "user_did";

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct AuthRequest {
    pub(crate) auth_as: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) from: Option<String>
}

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct LogOutRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) from: Option<String>
}

const OAUTH_PROTECTED_RESOURCE: &str = "/.well-known/oauth-protected-resource";
#[derive(Debug, Deserialize)]
struct OAuthProtectedResource {
    authorization_servers: [Url; 1],
}

const OAUTH_AUTHORIZATION_SERVER: &str = "/.well-known/oauth-authorization-server";
#[derive(Debug, Deserialize)]
struct OAuthAuthorizationServer {
    authorization_endpoint: Url,
    token_endpoint: Url,
    pushed_authorization_request_endpoint: Url,
    revocation_endpoint: Url
}

#[derive(Deserialize)]
struct PushAuthorization {
    request_uri: Url,
}

async fn get_dpop_key(state: &Arc<AppState>) -> Result<&DpopKey, anyhow::Error> {
    static DPOP_KEY: OnceCell<DpopKey> = OnceCell::const_new();
    let dpop_key: Result<&DpopKey, anyhow::Error> = DPOP_KEY.get_or_try_init(async || {
        let dpop_key: Option<DpopKey> = sqlx::query_scalar("SELECT dpop_key FROM dpop_key WHERE id = 1;")
            .fetch_optional(&state.db)
            .await?.and_then(|pem: String| match DpopKey::from_pkcs8_pem(&pem) {
                Ok(key) => Some(key),
                Err(e) => {
                    log::error!("Issue decoding DPoP key: {}", e);
                    None
                }
            });
        Ok(if let Some(key) = dpop_key { key } else {
            let key = DpopKey::generate()?;
            sqlx::query("INSERT INTO dpop_key (id, dpop_key) VALUES (1, ?) ON CONFLICT(id) DO UPDATE SET dpop_key = excluded.dpop_key;")
                .bind(key.to_pkcs8_pem().as_str())
                .execute(&state.db)
                .await?;
            key
        })
    }).await;
    dpop_key
}

#[derive(Debug)]
pub(crate) struct WrappedRequestBuilder {
    client: DPoPClient,
    delegate: RequestBuilder
}

macro_rules! _delegate {
    (
        $(
            $method:ident$(<$($type_name:ident),*>)?($($name:ident: $type:ty),*)
            $( where { $($bounds:tt)+ } )?
        ;)*
    ) => {$(
        pub(crate) fn $method$(<$($type_name),*>)?(self, $($name: $type),*) -> WrappedRequestBuilder
            $(where $($bounds)+)?
        {
            WrappedRequestBuilder {
                client: self.client,
                delegate: self.delegate.$method$(::<$($type_name),*>)?($($name),*)
            }
        }
    )*};
    (@last_of $head:ident) => {
        $head
    };
    (@last_of $head:ident $($tail:ident)+) => {
        _delegate!($($tail)+)
    };
}

impl WrappedRequestBuilder {
    _delegate! {
        header<K, V>(key: K, value: V) where {
            HeaderName: TryFrom<K>, <HeaderName as TryFrom<K>>::Error: Into<http::Error>,
            HeaderValue: TryFrom<V>, <HeaderValue as TryFrom<V>>::Error: Into<http::Error>
        };
        headers(headers: HeaderMap);
        basic_auth<U, P>(username: U, password: Option<P>) where {
            U: Display,
            P: Display
        };
        bearer_auth<T>(token: T) where {
            T: Display
        };
        body<T>(body: T) where {
            T: Into<Body>
        };
        timeout(timeout: Duration);
        //multipart(multipart: reqwest::multipart::Form);
        query<T>(query: &T) where { T: Serialize + ?Sized };
        version(version: Version);
        form<T>(form: &T) where { T: Serialize + ?Sized };
        json<T>(json: &T) where { T: Serialize + ?Sized };
    }

    pub fn build(self) -> Result<Request, anyhow::Error> {
        Ok(self.delegate.build()?)
    }

    pub fn build_split(self) -> (DPoPClient, Result<Request, anyhow::Error>) {
        (self.client, self.delegate.build().map_err(|e| e.into()))
    }

    pub async fn send(self) -> Result<Response, anyhow::Error> {
        self.client.http_client_impl(self.delegate.build()?).await
    }

    pub fn try_clone(&self) -> Option<WrappedRequestBuilder> {
        self.delegate.try_clone().map(|b| {
            WrappedRequestBuilder { client: self.client.clone(), delegate: b }
        })
    }
}

#[derive(Debug, Clone)]
pub(crate) struct DPoPClient {
    client: reqwest::Client,
    session: Session,
    state: Arc<AppState>,
    send_dpop: bool,
    send_auth: bool
}

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub(crate) struct StdAnyhowError(#[from] anyhow::Error);

impl <'a> AsyncHttpClient<'a> for DPoPClient {
    type Error = StdAnyhowError;
    type Future = Pin<Box<dyn Future<Output = Result<HttpResponse, Self::Error>> + Send + 'a>>;

    fn call(&'a self, req: HttpRequest) -> Self::Future {
        Box::pin(self._async_http_client_impl_typed(req))
    }
}

impl DPoPClient {
    pub fn new(client: reqwest::Client, session: Session, state: Arc<AppState>) -> DPoPClient {
        DPoPClient {
            client, session, state,
            send_dpop: true,
            send_auth: true
        }
    }

    pub fn no_dpop(self) -> DPoPClient {
        DPoPClient {
            send_dpop: false,
            send_auth: false,
            ..self
        }
    }

    pub fn no_auth(self) -> DPoPClient {
        DPoPClient {
            send_auth: false,
            ..self
        }
    }

    async fn _async_http_client_impl_typed(&self, req: HttpRequest) -> Result<HttpResponse, StdAnyhowError> {
        self._async_http_client_impl(req).await.map_err(|e| StdAnyhowError(e))
    }

    async fn _async_http_client_impl(&self, req: HttpRequest) -> Result<HttpResponse, anyhow::Error> {
        let resp = self.http_client_impl(req.try_into()?).await?;

        let mut builder = http::Response::builder().status(resp.status());

        #[cfg(not(target_arch = "wasm32"))] {
            builder = builder.version(resp.version());
        }

        for (name, value) in resp.headers().iter() {
            builder = builder.header(name, value);
        }

        return Ok(builder.body(resp.bytes().await?.to_vec())?);
    }

    async fn http_client_impl(&self, req: Request) -> Result<Response, anyhow::Error> {
        let s = self;
        let dpop_key = get_dpop_key(&s.state).await?;

        let mut retried_dpop = false;
        let mut retried_refresh = false;
        loop {
            let nonce: Option<String> = s.session.get(DPOP_NONCE_KEY).await?;

            let mut req = req.try_clone().ok_or_else(|| anyhow!("Cannot use DPoP wrapper on streamed request body"))?;
            let url = req.url().clone();
            let should_send_auth = self.send_auth && {
                // Only send auth if the target endpoint matches the user's PDS
                // We send DPoP in other scenarios too (e.g., talking to auth server)
                let pds: Option<String> = self.session.get(PDS_KEY).await?;
                let url = req.url();
                // is there a better way to do this?
                match pds {
                    Some(pds) => url.as_str().starts_with(&pds),
                    _ => false
                }
            };
            if should_send_auth {
                validate_session(&self.session).await?;
            }
            let access_token: Option<AccessToken> = if should_send_auth {
                self.session.get(ACCESS_TOKEN_KEY).await?
            } else {
                None
            };
            if self.send_dpop {
                let method = req.method().clone();
                req.headers_mut().insert(
                    "DPoP", HeaderValue::from_str(
                        &dpop_key.proof(method.as_str(), &url.to_string(), access_token.as_ref().map(|t| t.secret().as_str()), nonce.as_ref().map(|s| s.as_str()))?
                    )?
                );
            }
            if should_send_auth && let Some(token) = access_token {
                req.headers_mut().insert(
                    AUTHORIZATION, HeaderValue::from_str(
                        &format!("DPoP {}", token.secret())
                    )?
                );
            }
            let mut resp = (&s.client).execute(req).await?;
            let nonce = resp.headers().get("DPoP-Nonce");
            if let Some(nonce) = nonce {
                self.session.insert(DPOP_NONCE_KEY, nonce.to_str()?).await?;
            }
            if !retried_dpop {
                if resp.status() == StatusCode::UNAUTHORIZED {
                    let auth_header = resp.headers().get(WWW_AUTHENTICATE);
                    if let Some(auth_header) = auth_header {
                        let auth_header = auth_header.to_str()?;
                        if auth_header.to_lowercase() == "dpop" || auth_header.to_lowercase().starts_with("dpop ") {
                            retried_dpop = true;
                            continue;
                        }
                    }
                } else if resp.status() == StatusCode::BAD_REQUEST {
                    // Seems to be an edge case of the authorization server endpoints -- they send a no-body 400 on DPoP challenges?
                    if let Some(_) = nonce {
                        retried_dpop = true;
                        continue;
                    }
                }
            }
            if !retried_refresh && should_send_auth {
                let mut should_try_refresh = false;
                let mut retry = false;
                if resp.status() == StatusCode::UNAUTHORIZED {
                    should_try_refresh = true;
                } else if resp.status() == StatusCode::BAD_REQUEST {
                    let mut payload: Vec<u8> = match resp.content_length() {
                        Some(s) => Vec::with_capacity(s as usize),
                        None => Vec::new()
                    };
                    while let Some(chunk) = resp.chunk().await? {
                        payload.append(&mut chunk.to_vec());
                    }
                    let payload: Result<Value, _> = serde_json::from_slice(&payload);
                    if let Ok(payload) = payload {
                        if let Some(Value::String(s)) = payload.get("error") {
                            if s == "ExpiredToken" {
                                should_try_refresh = true;
                            }
                        }
                    }
                }
                if should_try_refresh {
                    let result: Result<_, anyhow::Error> = (async || {
                        let pds: Option<String> = self.session.get(PDS_KEY).await?;
                        let refresh_token: Option<RefreshToken> = self.session.get(REFRESH_TOKEN_KEY).await?;
                        match (pds, refresh_token) {
                            (Some(pds), Some(refresh_token)) => {
                                let auth_server = auth_server_for(&pds).await?;

                                // TODO: do this properly!!
                                let client_id = format!("http://localhost?{}", serde_html_form::to_string(BTreeMap::from([
                                    ("redirect_uri", "http://127.0.0.1:8632/auth/callback"),
                                    ("scope", &format!("atproto include:app.bsky.authFullApp?{}", serde_html_form::to_string(BTreeMap::from([
                                        ("aud", &self.state.atproto_defaults.appview_did)
                                    ]))?)),
                                ]))?);

                                let client = AtProtoClient::new(ClientId::new(client_id))
                                    .set_token_uri(TokenUrl::new(auth_server.token_endpoint.to_string())?);
                                let no_auth_client = self.clone().no_auth();
                                let token_result = client.exchange_refresh_token(&refresh_token)
                                    .request_async(&no_auth_client).await?;
                                match token_result.refresh_token() {
                                    Some(refresh_token) => self.session.insert(REFRESH_TOKEN_KEY, refresh_token.to_owned()).await?,
                                    _ => {}
                                }
                                self.session.insert(ACCESS_TOKEN_KEY, token_result.access_token().to_owned()).await?;
                                retry = true;
                            }
                            _ => {}
                        }
                        Ok(())
                    })().await;
                    match result {
                        Err(e) => {
                            clear_session(&self.session).await?;
                            return Err(e);
                        },
                        _ => {}
                    }
                }
                if retry {
                    retried_refresh = true;
                    retried_dpop = false;
                    continue;
                }
            }
            return Ok(resp);
        }
    }

    pub fn get<U: IntoUrl>(&self, url: U) -> WrappedRequestBuilder {
        self.request(Method::GET, url)
    }

    pub fn post<U: IntoUrl>(&self, url: U) -> WrappedRequestBuilder {
        self.request(Method::POST, url)
    }

    pub fn put<U: IntoUrl>(&self, url: U) -> WrappedRequestBuilder {
        self.request(Method::PUT, url)
    }

    pub fn patch<U: IntoUrl>(&self, url: U) -> WrappedRequestBuilder {
        self.request(Method::PATCH, url)
    }

    pub fn delete<U: IntoUrl>(&self, url: U) -> WrappedRequestBuilder {
        self.request(Method::DELETE, url)
    }

    pub fn head<U: IntoUrl>(&self, url: U) -> WrappedRequestBuilder {
        self.request(Method::HEAD, url)
    }

    pub fn request<U: IntoUrl>(&self, method: Method, url: U) -> WrappedRequestBuilder {
        WrappedRequestBuilder {
            client: self.clone(),
            delegate: self.client.request(method, url)
        }
    }

    pub async fn xrpc_query(&self, endpoint: &str, appview: AppView) -> Result<WrappedRequestBuilder, anyhow::Error> {
        validate_session(&self.session).await?;
        let pds = self.session.get(PDS_KEY).await?;
        let pds_or_fallback = pds.as_ref().unwrap_or(&self.state.atproto_defaults.appview_endpoint);
        let endpoint = if endpoint.starts_with("/") {
            &endpoint[1..]
        } else {
            endpoint
        };
        let mut wrapped = self.get(format!("{}/{}", pds_or_fallback, endpoint));
        let appview = match appview {
            AppView::Use(ref appview) => Some(appview),
            AppView::Default => Some(&self.state.atproto_defaults.appview_did),
            AppView::None => None
        };
        if let Some(_) = pds && let Some(appview) = appview {
            wrapped = wrapped.header("Atproto-Proxy", appview.to_string());
        }
        Ok(wrapped)
    }

    pub async fn xrpc_procedure(&self, endpoint: &str, appview: AppView) -> Result<WrappedRequestBuilder, anyhow::Error> {
        validate_session(&self.session).await?;
        let pds = self.session.get(PDS_KEY).await?;
        let pds_or_fallback = pds.as_ref().unwrap_or(&self.state.atproto_defaults.appview_endpoint);
        let endpoint = if endpoint.starts_with("/") {
            &endpoint[1..]
        } else {
            endpoint
        };
        let mut wrapped = self.post(format!("{}/{}", pds_or_fallback, endpoint));
        let appview = match appview {
            AppView::Use(ref appview) => Some(appview),
            AppView::Default => Some(&self.state.atproto_defaults.appview_did),
            AppView::None => None
        };
        if let Some(_) = pds && let Some(appview) = appview {
            wrapped = wrapped.header("Atproto-Proxy", appview.to_string());
        }
        Ok(wrapped)
    }

    pub(crate) fn execute(
        &self,
        request: Request,
    ) -> impl Future<Output = Result<Response, crate::Error>> {
        async {
            Ok(self.http_client_impl(request).await?)
        }
    }
}

pub(crate) enum AppView {
    Use(FragmentDID),
    Default,
    None
}

impl FromRequestParts<Arc<AppState>> for DPoPClient {
    type Rejection = Error;

    async fn from_request_parts(
        parts: &mut http::request::Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let session: Session = Session::from_request_parts(parts, state).await.map_err(|(s,m)| {
            Error::StatusWithInternalMessage(s, anyhow!(m))
        })?;
        Ok(DPoPClient::new(Client::new(), session, state.clone()))
    }
}

pub(crate) trait ResponseExt {
    fn promote_status_err(self) -> Result<Self, Error> where Self: Sized;
}

impl ResponseExt for Response {
    fn promote_status_err(self) -> Result<Self, Error> where Self: Sized {
        if self.status() == StatusCode::UNAUTHORIZED {
            Err(Error::Status(StatusCode::UNAUTHORIZED))
        } else {
            Ok(self.error_for_status()?)
        }
    }
}

async fn clear_session(session: &Session) -> Result<(), anyhow::Error> {
    if None != session.id() {
        session.flush().await?;
    }
    Ok(())
}

#[debug_handler]
pub(crate) async fn logout(dpop_client: DPoPClient, origin: Origin, session: Session, Query(logout_request): Query<LogOutRequest>, state: State<Arc<AppState>>) -> Result<impl IntoResponse, Error> {
    let pds: Option<String> = session.get(PDS_KEY).await?;
    let access_token: Option<AccessToken> = session.get(ACCESS_TOKEN_KEY).await?;
    let refresh_token: Option<RefreshToken> = session.get(REFRESH_TOKEN_KEY).await?;
    if let Some(pds) = pds && let Some(access) = access_token {
        let auth_server = auth_server_for(&pds).await?;

        // TODO: do this properly!!
        let client_id = format!("http://localhost?{}", serde_html_form::to_string(BTreeMap::from([
            ("redirect_uri", "http://127.0.0.1:8632/auth/callback"),
            ("scope", &format!("atproto include:app.bsky.authFullApp?{}", serde_html_form::to_string(BTreeMap::from([
                ("aud", &state.atproto_defaults.appview_did)
            ]))?)),
        ]))?);

        let client = AtProtoClient::new(ClientId::new(client_id))
            .set_revocation_url(RevocationUrl::new(auth_server.revocation_endpoint.to_string())?);

        let req = client.revoke_token(oauth2::StandardRevocableToken::AccessToken(access))?;
        let dpop_client = dpop_client.no_auth();
        let revoke_access = req.request_async(&dpop_client);
        let mut revoke_refresh = None;
        if let Some(refresh) = refresh_token {
            let req = client.revoke_token(oauth2::StandardRevocableToken::RefreshToken(refresh))?;
            revoke_refresh = Some(req.request_async(&dpop_client));
        }
        match revoke_access.await {
            Err(e) => log::error!("Error revoking access token: {}", e),
            _ => {}
        }
        match revoke_refresh {
            Some(revoke_refresh) => match revoke_refresh.await {
                Err(e) => log::error!("Error revoking refresh token: {}", e),
                _ => {}
            }
            _ => {}
        }
    }

    clear_session(&session).await?;

    Ok(Redirect::temporary(&format!("{}://{}/{}", origin.proto, origin.host, logout_request.from.as_ref().map(|s| {
        if s.starts_with("/") {
            &s[1..]
        } else {
            &s
        }
    }).unwrap_or_default())))
}

pub(crate) async fn authed_did(session: &Session) -> Result<Option<DID>, anyhow::Error> {
    Ok(if session.get_value(ACCESS_TOKEN_KEY).await?.is_some() && let Some(did) = session.get::<DID>(USER_DID_KEY).await? {
        Some(did)
    } else {
        None
    })
}

async fn validate_session(session: &Session) -> Result<(), anyhow::Error> {
    if let None = authed_did(session).await? {
        // We need to send the access token _but_... we can't
        clear_session(session).await?;
    }
    Ok(())
}

#[debug_handler]
pub(crate) async fn authorize(origin: Origin, session: Session, Query(auth_request): Query<AuthRequest>, state: State<Arc<AppState>>) -> Result<impl IntoResponse, Error> {
    let dev = state.dev;
    let handle_or_did = auth_request.auth_as;

    clear_session(&session).await?;

    // TODO: share this resolver's cache?
    let mut resolver = IdResolver::new(IdentityResolverOpts {
        plc_url: None,
        did_cache: None,
        timeout: None,
        backup_nameservers: None,
    });

    let did = if handle_or_did.starts_with("did:") { handle_or_did } else {
        resolver.handle
            .resolve(&handle_or_did)
            .await?
            .ok_or_else(|| Error::Status(StatusCode::BAD_REQUEST))?
    };

    let atproto_data = resolver.did.resolve_no_cache(&did).await?
        .ok_or_else(|| Error::Status(StatusCode::BAD_REQUEST))?;

    let pds = atproto_data.service.unwrap_or(vec![])
        .into_iter()
        .find(|s| s.id == "#atproto_pds" && s.r#type == "AtprotoPersonalDataServer")
        .map(|s| s.service_endpoint)
        .ok_or_else(|| Error::Status(StatusCode::BAD_REQUEST))?;

    let auth_server = auth_server_for(&pds).await?;

    session.insert(PDS_KEY, pds).await?;

    let root_uri = format!("{}://{}", origin.proto, origin.host);

    let redirect_uri = format!("{}/auth/callback", root_uri);
    let client_id = format!("http://localhost?{}", serde_html_form::to_string(BTreeMap::from([
        ("redirect_uri", &redirect_uri),
        ("scope", &format!("atproto include:app.bsky.authFullApp?{}", serde_html_form::to_string(BTreeMap::from([
            ("aud", &state.atproto_defaults.appview_did)
        ]))?)),
    ]))?);

    let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

    session.insert(PKCE_VERIFIER_KEY, pkce_verifier).await?;

    // Only watch, as we shouldn't be sending a DPoP key for a not-logged-in user
    let http_client = DPoPClient::new(Client::new(), session.clone(), state.0.clone()).no_dpop();

    let csrf_token = CsrfToken::new_random();
    let request_uri: PushAuthorization = http_client.post(auth_server.pushed_authorization_request_endpoint.clone())
        .form(&[
            ("response_type", "code"),
            ("client_id", client_id.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
            ("scope", &format!("atproto include:app.bsky.authFullApp?{}", serde_html_form::to_string(HashMap::from([
                ("aud", &state.atproto_defaults.appview_did)
            ]))?)),
            ("state", csrf_token.secret()),
            ("code_challenge", pkce_challenge.as_str()),
            ("code_challenge_method", "S256"),
        ]).send().await?.promote_status_err()?.json().await?;

    let client = AtProtoClient::new(ClientId::new(client_id))
        .set_auth_uri(AuthUrl::new(auth_server.authorization_endpoint.to_string())?)
        .set_token_uri(TokenUrl::new(auth_server.token_endpoint.to_string())?)
        // Set the URL the user will be redirected to after the authorization process.
        .set_redirect_uri(RedirectUrl::new(redirect_uri)?);

    let (auth_url, _) = client
        .authorize_url(|| csrf_token.clone())
        .add_extra_param("request_uri", request_uri.request_uri.as_str())
        .url();

    session.insert(CSRF_TOKEN_KEY, csrf_token).await?;

    if let Some(from) = auth_request.from {
        let from_path = if from.starts_with("/") {
            &from[1..]
        } else {
            &from
        };
        session.insert(PREVIOUS_PATH_KEY, from_path).await?;
    }

    Ok(Redirect::to(auth_url.as_str()))
}

async fn auth_server_for(pds: &str) -> Result<OAuthAuthorizationServer, anyhow::Error> {
    let protected: OAuthProtectedResource = reqwest::get(format!("{}{}", pds, OAUTH_PROTECTED_RESOURCE))
        .await?.error_for_status()?.json().await?;
    Ok(reqwest::get(format!("{}{}", protected.authorization_servers[0], OAUTH_AUTHORIZATION_SERVER))
        .await?.error_for_status()?.json().await?)
}

#[derive(Deserialize)]
pub(crate) struct Callback {
    state: CsrfToken,
    code: String
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct AtProtoExtras {
    sub: DID,
}
impl ExtraTokenFields for AtProtoExtras {}

type AtProtoClient<
    HasAuthUrl = oauth2::EndpointNotSet,
    HasDeviceAuthUrl = oauth2::EndpointNotSet,
    HasIntrospectionUrl = oauth2::EndpointNotSet,
    HasRevocationUrl = oauth2::EndpointNotSet,
    HasTokenUrl = oauth2::EndpointNotSet,
> = oauth2::Client<
    oauth2::basic::BasicErrorResponse,
    oauth2::StandardTokenResponse<AtProtoExtras, oauth2::basic::BasicTokenType>,
    oauth2::StandardTokenIntrospectionResponse<AtProtoExtras, oauth2::basic::BasicTokenType>,
    oauth2::StandardRevocableToken,
    oauth2::basic::BasicRevocationErrorResponse,
    HasAuthUrl,
    HasDeviceAuthUrl,
    HasIntrospectionUrl,
    HasRevocationUrl,
    HasTokenUrl,
>;

#[debug_handler]
pub(crate) async fn callback(origin: Origin, Query(callback): Query<Callback>, session: Session, state: State<Arc<AppState>>) -> Result<impl IntoResponse, Error> {
    let expected_state: Option<CsrfToken> = session.remove(CSRF_TOKEN_KEY).await?;
    let found_state = Some(callback.state.into_secret());
    let expected_state = expected_state.map(|t| t.into_secret());
    if expected_state != found_state {
        return Err(Error::Status(StatusCode::BAD_REQUEST));
    }
    let pkce_verifier: PkceCodeVerifier = session.remove(PKCE_VERIFIER_KEY).await?.ok_or(Error::Status(StatusCode::BAD_REQUEST))?;
    let pds: Url = session.get(PDS_KEY).await?.ok_or(Error::Status(StatusCode::BAD_REQUEST))?;

    let auth_server = auth_server_for(pds.as_str()).await?;

    // TODO: reduplicate
    let root_uri = format!("{}://{}", origin.proto, origin.host);

    let redirect_uri = format!("{}/auth/callback", root_uri);
    let client_id = format!("http://localhost?{}", serde_html_form::to_string(BTreeMap::from([
        ("redirect_uri", &redirect_uri),
        ("scope", &format!("atproto include:app.bsky.authFullApp?{}", serde_html_form::to_string(BTreeMap::from([
            ("aud", &state.atproto_defaults.appview_did)
        ]))?)),
    ]))?);

    let client = AtProtoClient::new(ClientId::new(client_id))
        .set_auth_uri(AuthUrl::new(auth_server.authorization_endpoint.to_string())?)
        .set_token_uri(TokenUrl::new(auth_server.token_endpoint.to_string())?)
        // Set the URL the user will be redirected to after the authorization process.
        .set_redirect_uri(RedirectUrl::new(redirect_uri)?);

    let http_client = DPoPClient::new(Client::new(), session.clone(), state.0.clone()).no_auth();

    let token_result = client
        .exchange_code(AuthorizationCode::new(callback.code))
        .set_pkce_verifier(pkce_verifier)
        .request_async(&http_client)
        .await?;

    match token_result.refresh_token() {
        Some(refresh_token) => session.insert(REFRESH_TOKEN_KEY, refresh_token.to_owned()).await?,
        _ => {}
    }
    session.insert(USER_DID_KEY, &token_result.extra_fields().sub).await?;
    session.insert(ACCESS_TOKEN_KEY, token_result.access_token().to_owned()).await?;

    Ok(Redirect::temporary(&format!("{}/{}", root_uri, session.get(PREVIOUS_PATH_KEY).await?.as_ref().map(|s: &String| {
        if s.starts_with("/") {
            &s[1..]
        } else {
            &s
        }
    }).unwrap_or_default())))
}

#[derive(Debug, Serialize)]
struct OAuthClientMetadata {
    client_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    client_name: Option<String>,
    grant_types: Vec<String>,
    scope: String,
    response_types: Vec<String>,
    redirect_uris: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    token_endpoint_auth_method: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    token_endpoint_auth_signing_alg: Option<String>,
    dpop_bound_access_tokens: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    jwks: Option<Value>
}

pub(crate) async fn client_metadata(origin: Origin) -> Result<Json<OAuthClientMetadata>, Error> {
    Err(anyhow!("Not yet implemented"))?
}
