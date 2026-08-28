pub const EXPIRATION: u64 = 3600;

pub struct Config {
    pub db_url: String,
    pub redis_url: String,
}

impl Default for Config {
    fn default() -> Self {
        let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL not set");
        let redis_url = std::env::var("REDIS_URL").expect("REDIS_URL not set");

        Self { db_url, redis_url }
    }
}
