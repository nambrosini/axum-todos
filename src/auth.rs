use axum::{RequestPartsExt, extract::FromRequestParts, http::request::Parts};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

use crate::{config::JWT_SECRET, error::ApiError};

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String, // subject: user id
    exp: usize,  // expiration (Unix timestamp)
    iat: usize,  // issued at
}

pub struct AuthUser(pub String);

impl<S: Send + Sync> FromRequestParts<S> for AuthUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| ApiError::Unauthorized)?;

        let claims = decode::<Claims>(
            bearer.token(),
            &DecodingKey::from_secret(JWT_SECRET),
            &Validation::default(),
        )
        .map_err(|_| ApiError::Unauthorized)?
        .claims;

        Ok(AuthUser(claims.sub))
    }
}

// let access_token = create_jwt(&user.id.to_string(), Duration::minutes(15))?;

pub fn create_jwt(user_id: &str, duration: Duration) -> Result<String, ApiError> {
    let now = Utc::now();
    let expires_at = now + duration;

    let claims = Claims {
        sub: user_id.to_owned(),
        exp: expires_at.timestamp() as usize,
        iat: now.timestamp() as usize,
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(JWT_SECRET),
    )
    .map_err(|e| ApiError::Internal(anyhow::anyhow!(e)))
}
