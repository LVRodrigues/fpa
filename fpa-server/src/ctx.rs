use axum::{
    extract::{FromRequestParts, OptionalFromRequestParts},
    http::request::Parts,
};
use log::trace;
use uuid::Uuid;

use crate::error::Error;

#[derive(Clone, Debug)]
pub struct Context {
    id: Uuid,
    tenant: Uuid,
    issuer: String,
    administrator: bool,
}

impl Context {
    pub fn new(id: Uuid, tenant: Uuid, issuer: String, administrator: bool) -> Self {
        Self {
            id,
            tenant,
            issuer,
            administrator,
        }
    }

    pub fn id(&self) -> &Uuid {
        &self.id
    }

    pub fn tenant(&self) -> &Uuid {
        &self.tenant
    }

    pub fn is_administrator(&self) -> bool {
        self.administrator
    }

    pub fn revoke_administration(&mut self) {
        self.administrator = false;
    }

    pub fn require_administrator(&self) -> Result<(), Error> {
        if self.is_administrator() {
            Ok(())
        } else {
            Err(Error::Forbidden)
        }
    }

    pub fn issuer(&self) -> &str {
        &self.issuer
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Context {
    type Rejection = Error;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Error> {
        trace!("Extracting the Context.");

        parts
            .extensions
            .get::<Context>()
            .cloned()
            .ok_or(Error::ContextInvalid)
    }
}

impl<S: Send + Sync> OptionalFromRequestParts<S> for Context {
    type Rejection = Error;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> Result<Option<Self>, Self::Rejection> {
        trace!("Extracting the optional Context.");

        let context = parts.extensions.get::<Context>();
        match context {
            Some(ctx) => Ok(Some(ctx.clone())),
            None => Ok(None),
        }
    }
}
