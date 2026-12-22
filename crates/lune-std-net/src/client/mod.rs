use hyper::{
    HeaderMap, Method, Response as HyperResponse, Uri,
    body::Incoming,
    header::{HOST, HeaderValue, LOCATION},
};

use mlua::prelude::*;
use url::Url;

use crate::{
    body::ReadableBody,
    client::{
        stream::{MaybeTlsStream, WsStream},
        tcp::TcpConfig,
    },
    shared::{request::Request, tcp::Tcp, websocket::Websocket},
};

pub mod rustls;
pub mod stream;
pub mod tcp;

mod fetch;
mod send;

pub use self::fetch::fetch;
pub use self::send::send;

const MAX_REDIRECTS: usize = 10;

/**
    Connects to a websocket at the given URL.
*/
pub async fn connect_ws(url: Url) -> LuaResult<Websocket<WsStream>> {
    let stream = WsStream::connect_url(url).await?;
    Ok(Websocket::from(stream))
}

/**
    Connects using plain TCP using the given host, port, and config.
*/
pub async fn connect_tcp(host: String, port: u16, config: TcpConfig) -> LuaResult<Tcp> {
    let tls = config.tls.unwrap_or_default();

    let stream = MaybeTlsStream::connect(&host, port, tls)
        .await
        .into_lua_err()?;

    if let Some(ttl) = config.ttl {
        stream.set_ttl(ttl).into_lua_err()?;
    }

    Ok(Tcp::from(stream))
}

/**
    Adds a `Host` header for the given URL, unless one was already provided.

    The port is included only when it is not the default one for the scheme.
*/
fn set_host_header(headers: &mut HeaderMap, url: &Url) -> Result<(), &'static str> {
    if headers.contains_key(HOST) {
        return Ok(());
    }

    if let Some(host) = url.host_str() {
        let host = match url.port() {
            Some(port) => format!("{host}:{port}"),
            None => host.to_string(),
        };
        let host = HeaderValue::from_str(&host).map_err(|_| "Invalid host in URL")?;
        headers.insert(HOST, host);
    }

    Ok(())
}

fn try_follow_redirect(
    url: &mut Url,
    request: &mut Request,
    response: &HyperResponse<Incoming>,
) -> Result<bool, &'static str> {
    if let Some((new_method, new_uri)) = check_redirect(request.inner.method().clone(), response) {
        if request.redirects.is_some_and(|r| r >= MAX_REDIRECTS) {
            return Err("Too many redirects");
        }

        if new_uri.host().is_some() {
            let new_url = new_uri
                .to_string()
                .parse()
                .map_err(|_| "Invalid redirect URL")?;
            *url = new_url;
            // A given Host header belongs to the previous URL
            request.inner.headers_mut().remove(HOST);
        } else {
            url.set_path(new_uri.path());
        }

        if new_method == Method::GET {
            *request.inner.body_mut() = ReadableBody::empty();
        }

        *request.inner.method_mut() = new_method;
        *request.inner.uri_mut() = new_uri;

        *request.redirects.get_or_insert_default() += 1;

        Ok(true)
    } else {
        Ok(false)
    }
}

fn check_redirect(method: Method, response: &HyperResponse<Incoming>) -> Option<(Method, Uri)> {
    if !response.status().is_redirection() {
        return None;
    }

    let location = response.headers().get(LOCATION)?;
    let location = location.to_str().ok()?;
    let location = location.parse().ok()?;

    let method = match response.status().as_u16() {
        301..=303 => Method::GET,
        _ => method,
    };

    Some((method, location))
}
