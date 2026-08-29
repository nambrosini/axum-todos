/// Redis cache TTL, in seconds, for cached todos.
pub const EXPIRATION: u64 = 3600;

/// Secret used to sign and verify JWTs.
pub const JWT_SECRET: &[u8] = b"your-secret-key";

/// Database and cache connection strings, loaded from the environment.
pub struct Config {
    pub db_url: String,
    pub redis_url: String,
}

impl Config {
    /// Reads `DATABASE_URL` and `REDIS_URL` from the environment.
    pub fn from_env() -> Result<Self, std::env::VarError> {
        Ok(Self {
            db_url: std::env::var("DATABASE_URL")?,
            redis_url: std::env::var("REDIS_URL")?,
        })
    }
}
