use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use log::{debug, error};
use serde::Serialize;
use serde_json::json;
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, strum_macros::AsRefStr)]
pub enum Error {
    Unauthorized,
    Forbidden,
    TermsAcceptanceRequired,
    PrivacyAcknowledgmentRequired,
    TermsChanged,
    PrivacyPolicyChanged,
    // ParamInvalid,
    NotFound,
    MultipleRowsAffected,
    KeyNotFound,
    JWKSNotFound,
    TokenInvalid,
    ContextInvalid,
    DatabaseConnection,
    DatabaseTransaction,
    RegisterUser,
    PersonalDataInvalid,
    CurrentPasswordInvalid,
    PasswordInvalid,
    PasswordForbidden,
    PasswordUnavailable,
    AccountUnavailable,
    AccountForbidden,
    DirectoryUnavailable,
    GroupConflict,
    ProjectCreate,
    ProjectNameDuplicated,
    ProjectFactorCreate,
    ProjectEmpiricalCreate,
    ProductivityInvalid,
    ProjectConstraints,
    ProjectUpdate,
    EmpiricalInvalid,
    FrontierCreate,
    FrontierNameDuplicated,
    FrontierUpdate,
    FrontierConstraints,
    NotFunctionData,
    NotFunctionTransaction,
    DerCountInvalid,
    DerDetailsInvalid,
    CountScopeInvalid,
    CountClosed,
    CountMetadataInvalid,
    CountBaselineRequired,
    FunctionCreate,
    FunctionTypeUpdateError,
    FunctionNameDuplicated,
    FunctionUpdate,
    FunctionConstraints,
}

impl core::fmt::Display for Error {
    fn fmt(&self, fmt: &mut core::fmt::Formatter) -> core::result::Result<(), core::fmt::Error> {
        write!(fmt, "{self:?}")
    }
}

impl std::error::Error for Error {}

/// Information about the error that occurred.
#[derive(Serialize, ToSchema)]
#[schema(as=Error)]
#[serde(rename = "Error")]
pub struct ErrorResponse<'a> {
    /// Error Unique Identifier
    id: Uuid,
    /// Error time.
    #[serde(with = "time::serde::rfc3339")]
    time: OffsetDateTime,
    /// Error title.
    error: &'a str,
    /// Error message.
    message: &'a str,
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        debug!("{}", self);

        let (code, message) = match self {
            Error::TokenInvalid
            | Error::ContextInvalid
            | Error::KeyNotFound
            | Error::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "AUTHENTICATION",
                    message: "Authentication error. Request a new Access Token.",
                },
            ),
            Error::TermsAcceptanceRequired => (
                StatusCode::FORBIDDEN,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "TERMS_ACCEPTANCE_REQUIRED",
                    message: "Accept the current terms of service to continue.",
                },
            ),
            Error::PrivacyAcknowledgmentRequired => (
                StatusCode::FORBIDDEN,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "PRIVACY_ACKNOWLEDGMENT_REQUIRED",
                    message: "Acknowledge the current privacy notice to continue.",
                },
            ),
            Error::PrivacyPolicyChanged => (
                StatusCode::CONFLICT,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "PRIVACY_POLICY_CHANGED",
                    message: "The privacy notice has changed. Review the current version.",
                },
            ),
            Error::TermsChanged => (
                StatusCode::CONFLICT,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "TERMS_CHANGED",
                    message: "The terms of service have changed. Review the current version.",
                },
            ),
            Error::Forbidden => (
                StatusCode::FORBIDDEN,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "AUTHORIZATION",
                    message: "Only organization administrators may perform this action.",
                },
            ),
            Error::NotFound => (
                StatusCode::NOT_FOUND,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "NOT_FOUND",
                    message: "Resource not found with the specified parameters.",
                },
            ),
            Error::MultipleRowsAffected => (
                StatusCode::CONFLICT,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "DATABASE_ERROR",
                    message: "Database in inconsistent state.",
                },
            ),
            Error::ProjectConstraints | Error::FrontierConstraints | Error::FunctionConstraints => {
                (
                    StatusCode::PRECONDITION_FAILED,
                    ErrorResponse {
                        id: Uuid::now_v7(),
                        time: OffsetDateTime::now_utc(),
                        error: "CONSTRAINT_ERROR",
                        message: "Registry has related data.",
                    },
                )
            }
            Error::JWKSNotFound | Error::DatabaseConnection | Error::DatabaseTransaction => (
                StatusCode::SERVICE_UNAVAILABLE,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "SERVICE_ERROR",
                    message: "Service temporarily unavailable.",
                },
            ),
            Error::CurrentPasswordInvalid => (
                StatusCode::BAD_REQUEST,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "CURRENT_PASSWORD_INVALID",
                    message: "The current password is incorrect.",
                },
            ),
            Error::PasswordInvalid => (
                StatusCode::UNPROCESSABLE_ENTITY,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "PASSWORD_INVALID",
                    message: "Check the password fields and choose a different new password.",
                },
            ),
            Error::PasswordForbidden => (
                StatusCode::FORBIDDEN,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "PASSWORD_FORBIDDEN",
                    message: "Password changes are unavailable for this account.",
                },
            ),
            Error::PasswordUnavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "PASSWORD_UNAVAILABLE",
                    message: "Could not confirm the password change.",
                },
            ),
            Error::DirectoryUnavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "DIRECTORY_UNAVAILABLE",
                    message: "The user directory is temporarily unavailable.",
                },
            ),
            Error::GroupConflict => (
                StatusCode::CONFLICT,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "GROUP_CONFLICT",
                    message: "Check the user's group and role assignments in Keycloak.",
                },
            ),
            Error::AccountUnavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "ACCOUNT_UNAVAILABLE",
                    message: "Your profile is temporarily unavailable. Please try again later.",
                },
            ),
            Error::AccountForbidden => (
                StatusCode::FORBIDDEN,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "ACCOUNT_FORBIDDEN",
                    message: "Your account does not have permission to access this profile.",
                },
            ),
            Error::PersonalDataInvalid => (
                StatusCode::UNPROCESSABLE_ENTITY,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "PERSONAL_DATA_INVALID",
                    message: "Check your first name, last name and email address.",
                },
            ),
            Error::ProductivityInvalid => (
                StatusCode::NOT_ACCEPTABLE,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "NOT_ACCEPTABLE",
                    message: "Productivity must have a value between 1 and 50.",
                },
            ),
            Error::CountClosed => (
                StatusCode::CONFLICT,
                ErrorResponse { id: Uuid::now_v7(), time: OffsetDateTime::now_utc(), error: "COUNT_CLOSED", message: "This count has been finalized." },
            ),
            Error::CountMetadataInvalid => (
                StatusCode::NOT_ACCEPTABLE,
                ErrorResponse { id: Uuid::now_v7(), time: OffsetDateTime::now_utc(), error: "COUNT_METADATA_INVALID", message: "Invalid count name, stage or source." },
            ),
            Error::CountBaselineRequired => (
                StatusCode::NOT_ACCEPTABLE,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "COUNT_BASELINE_REQUIRED",
                    message: "An enhancement count requires a finalized application count in the same frontier.",
                },
            ),
            Error::CountScopeInvalid => (
                StatusCode::NOT_ACCEPTABLE,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "COUNT_SCOPE_INVALID",
                    message: "Function actions or previous points are incompatible with the count type.",
                },
            ),
            Error::DerDetailsInvalid => (
                StatusCode::NOT_ACCEPTABLE,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "NOT_ACCEPTABLE",
                    message: "The selected DERs must belong to referenced files and specific DER names must be unique and valid.",
                },
            ),
            Error::DerCountInvalid => (
                StatusCode::NOT_ACCEPTABLE,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "NOT_ACCEPTABLE",
                    message: "The transaction DER count must be a positive integer.",
                },
            ),
            Error::EmpiricalInvalid => (
                StatusCode::NOT_ACCEPTABLE,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "NOT_ACCEPTABLE",
                    message: "Empirical adjustment factors must have a value between 0 and 100.",
                },
            ),
            Error::ProjectNameDuplicated
            | Error::FrontierNameDuplicated
            | Error::FunctionNameDuplicated => (
                StatusCode::CONFLICT,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "NAME_DUPLICATED",
                    message: "The name must be unique for this scope.",
                },
            ),
            Error::NotFunctionData
            | Error::NotFunctionTransaction
            | Error::FunctionTypeUpdateError => (
                StatusCode::NOT_ACCEPTABLE,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "NOT_ACCEPTABLE",
                    message: "The Function Type is not valid for this scope.",
                },
            ),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                ErrorResponse {
                    id: Uuid::now_v7(),
                    time: OffsetDateTime::now_utc(),
                    error: "SERVICE_ERROR",
                    message: "Internal service error.",
                },
            ),
        };

        error!("{}", json!(message));
        (code, Json(json!(message))).into_response()
    }
}

impl From<reqwest::Error> for Error {
    fn from(value: reqwest::Error) -> Self {
        error!("{}", value);
        Error::JWKSNotFound
    }
}

impl From<jsonwebtoken::errors::Error> for Error {
    fn from(value: jsonwebtoken::errors::Error) -> Self {
        error!("{}", value);
        Error::TokenInvalid
    }
}

impl From<sea_orm::DbErr> for Error {
    fn from(_: sea_orm::DbErr) -> Self {
        // Database errors can include submitted values, such as duplicate names.
        Error::DatabaseTransaction
    }
}
