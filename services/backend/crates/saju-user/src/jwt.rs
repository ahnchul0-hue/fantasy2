use chrono::{Duration, Utc};
use jsonwebtoken::{encode, decode, Header, Algorithm, EncodingKey, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use saju_common::types::UserId;
use uuid::Uuid;

/// Access token claims (15 min lifetime)
#[derive(Debug, Serialize, Deserialize)]
pub struct AccessTokenClaims {
    pub sub: String,          // user_id UUID string
    pub provider: String,
    pub tier: String,         // free|per_reading|standard|premium
    pub device_id: String,
    pub iat: i64,
    pub exp: i64,
}

/// Refresh token claims (30 day lifetime)
#[derive(Debug, Serialize, Deserialize)]
pub struct RefreshTokenClaims {
    pub sub: String,
    pub device_id: String,
    pub jti: String,          // unique token ID for rotation
    pub iat: i64,
    pub exp: i64,
}

pub struct JwtService {
    encoding_key: EncodingKey,
    decoding_key: DecodingKey,
}

impl JwtService {
    /// Create from RSA PEM key strings
    pub fn new(private_key_pem: &str, public_key_pem: &str) -> Result<Self, jsonwebtoken::errors::Error> {
        let encoding_key = EncodingKey::from_rsa_pem(private_key_pem.as_bytes())?;
        let decoding_key = DecodingKey::from_rsa_pem(public_key_pem.as_bytes())?;
        Ok(Self { encoding_key, decoding_key })
    }

    /// Generate an access token (15 min TTL)
    pub fn generate_access_token(
        &self,
        user_id: UserId,
        provider: &str,
        tier: &str,
        device_id: &str,
    ) -> Result<String, jsonwebtoken::errors::Error> {
        let now = Utc::now();
        let claims = AccessTokenClaims {
            sub: user_id.0.to_string(),
            provider: provider.to_string(),
            tier: tier.to_string(),
            device_id: device_id.to_string(),
            iat: now.timestamp(),
            exp: (now + Duration::minutes(15)).timestamp(),
        };
        let header = Header::new(Algorithm::RS256);
        encode(&header, &claims, &self.encoding_key)
    }

    /// Generate a refresh token (30 day TTL) with unique jti
    pub fn generate_refresh_token(
        &self,
        user_id: UserId,
        device_id: &str,
    ) -> Result<(String, String), jsonwebtoken::errors::Error> {
        let now = Utc::now();
        let jti = Uuid::new_v4().to_string();
        let claims = RefreshTokenClaims {
            sub: user_id.0.to_string(),
            device_id: device_id.to_string(),
            jti: jti.clone(),
            iat: now.timestamp(),
            exp: (now + Duration::days(30)).timestamp(),
        };
        let header = Header::new(Algorithm::RS256);
        let token = encode(&header, &claims, &self.encoding_key)?;
        Ok((token, jti))
    }

    /// Verify and decode an access token
    pub fn verify_access_token(&self, token: &str) -> Result<AccessTokenClaims, jsonwebtoken::errors::Error> {
        let validation = Validation::new(Algorithm::RS256);
        let token_data = decode::<AccessTokenClaims>(token, &self.decoding_key, &validation)?;
        Ok(token_data.claims)
    }

    /// Decode refresh token claims (for rotation check)
    pub fn decode_refresh_token(&self, token: &str) -> Result<RefreshTokenClaims, jsonwebtoken::errors::Error> {
        let validation = Validation::new(Algorithm::RS256);
        let token_data = decode::<RefreshTokenClaims>(token, &self.decoding_key, &validation)?;
        Ok(token_data.claims)
    }
}
