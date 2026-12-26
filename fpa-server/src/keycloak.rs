use std::collections::HashMap;

use axum::http::{header, HeaderMap, StatusCode, Uri};
use reqwest::{Client, Method, RequestBuilder, Response};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{ctx::Context, error::Error, handlers::personal_data::PasswordChange, state::AppState};

/// Use the internal URL for the validated issuer, including when the browser
/// authenticated through its public alias. Never take the destination from a request body.
pub struct AccountService<'a> {
    client: &'a Client,
    realm: String,
    host: String,
    authorization: header::HeaderValue,
    user: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    id: Uuid,
    username: String,
    #[serde(default)]
    pub first_name: String,
    #[serde(default)]
    pub last_name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub email_verified: bool,
    #[serde(default)]
    attributes: HashMap<String, Vec<String>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountUpdate<'a> {
    username: &'a str,
    first_name: &'a str,
    last_name: &'a str,
    email: &'a str,
    attributes: &'a HashMap<String, Vec<String>>,
}

impl<'a> AccountService<'a> {
    pub fn new(state: &'a AppState, ctx: &Context, headers: &HeaderMap) -> Result<Self, Error> {
        let realm = state
            .configuration()
            .jwks
            .iter()
            .find(|source| source.issuer == ctx.issuer())
            .and_then(|source| source.url.strip_suffix("/protocol/openid-connect/certs"))
            .ok_or(Error::AccountUnavailable)?;
        // Keycloak checks the token issuer against the request host. The browser
        // uses the public host even when the API connects through Docker DNS.
        let issuer = ctx
            .issuer()
            .parse::<Uri>()
            .map_err(|_| Error::AccountUnavailable)?;
        let host = issuer
            .authority()
            .ok_or(Error::AccountUnavailable)?
            .to_string();
        let mut authorization = headers
            .get(header::AUTHORIZATION)
            .cloned()
            .ok_or(Error::Unauthorized)?;
        authorization.set_sensitive(true);
        Ok(Self {
            client: &state.account_client,
            realm: realm.to_owned(),
            host,
            authorization,
            user: *ctx.id(),
        })
    }

    pub(crate) fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.client
            .request(method, format!("{}/{}", self.realm, path))
            .header(header::HOST, &self.host)
            .header(header::AUTHORIZATION, self.authorization.clone())
            .header(header::ACCEPT, "application/json")
    }

    pub async fn is_administrator(&self) -> Result<bool, Error> {
        let response = self
            .request(Method::GET, "fpa/users/administrator")
            .send()
            .await
            .map_err(|_| Error::DirectoryUnavailable)?;
        match response.status() {
            StatusCode::NO_CONTENT => Ok(true),
            StatusCode::FORBIDDEN => Ok(false),
            StatusCode::UNAUTHORIZED => Err(Error::Unauthorized),
            _ => Err(Error::DirectoryUnavailable),
        }
    }

    pub async fn read(&self) -> Result<Account, Error> {
        let response = self
            .request(Method::GET, "account")
            .send()
            .await
            .map_err(|_| Error::AccountUnavailable)?;
        let account = checked(response)?
            .json::<Account>()
            .await
            .map_err(|_| Error::AccountUnavailable)?;
        if account.id != self.user {
            return Err(Error::AccountForbidden);
        }
        Ok(account)
    }

    pub async fn update(
        &self,
        first_name: &str,
        last_name: &str,
        email: &str,
    ) -> Result<Account, Error> {
        // Keycloak treats the update as a replacement. Preserve its username and
        // custom attributes and never accept either from the FPA form.
        let current = self.read().await?;
        let input = AccountUpdate {
            username: &current.username,
            first_name,
            last_name,
            email,
            attributes: &current.attributes,
        };
        let response = self
            .request(Method::POST, "account")
            .json(&input)
            .send()
            .await
            .map_err(|_| Error::AccountUnavailable)?;
        checked(response)?;
        self.read().await
    }

    pub async fn change_password(&self, input: &PasswordChange) -> Result<(), Error> {
        let response = self
            .request(Method::POST, "fpa/password")
            .json(input)
            .send()
            .await
            .map_err(|_| Error::PasswordUnavailable)?;
        match response.status() {
            StatusCode::NO_CONTENT => Ok(()),
            StatusCode::BAD_REQUEST => Err(Error::CurrentPasswordInvalid),
            StatusCode::UNAUTHORIZED => Err(Error::Unauthorized),
            StatusCode::FORBIDDEN => Err(Error::PasswordForbidden),
            StatusCode::UNPROCESSABLE_ENTITY => Err(Error::PasswordInvalid),
            _ => Err(Error::PasswordUnavailable),
        }
    }
}

fn checked(response: Response) -> Result<Response, Error> {
    match response.status() {
        StatusCode::OK | StatusCode::NO_CONTENT => Ok(response),
        StatusCode::UNAUTHORIZED => Err(Error::Unauthorized),
        StatusCode::FORBIDDEN => Err(Error::AccountForbidden),
        StatusCode::BAD_REQUEST | StatusCode::CONFLICT | StatusCode::UNPROCESSABLE_ENTITY => {
            Err(Error::PersonalDataInvalid)
        }
        _ => Err(Error::AccountUnavailable),
    }
}
