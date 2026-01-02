#[derive(Debug, Clone, Eq, PartialEq, clap::Parser)]
pub struct Config {
    #[arg(long, env = "APPLICATION_HOST", default_value = "0.0.0.0")]
    host: std::net::IpAddr,
    #[arg(long, env = "APPLICATION_PORT", default_value = "3000")]
    port: u16,
    #[arg(long, env = "APPLICATION_SECRET", default_value = "secret key")]
    secret: String,
    #[arg(long, env, default_value = "postgresql://localhost:5432/postgres")]
    database_url: url::Url,
    #[arg(long, env, default_value = "redis://localhost:6379/0")]
    redis_url: url::Url,
    #[arg(long, env = "MONGO_DB_NAM", default_value = "db")]
    mongo_db: String,
}

impl Config {
    pub fn init() -> eyre::Result<Self> {
        use clap::Parser as _;
        let config = Self::try_parse()?;
        Ok(config)
    }

    pub fn addr(&self) -> std::net::SocketAddr {
        std::net::SocketAddr::new(self.host, self.port)
    }

    pub fn secret(&self) -> &str {
        self.secret.as_str()
    }

    pub fn database_url(&self) -> &str {
        self.database_url.as_str()
    }

    pub fn redis_url(&self) -> &str {
        self.redis_url.as_str()
    }

    pub fn hasher(&self) -> eyre::Result<hasher::Hasher<'_>> {
        hasher::Hasher::init(self.secret().as_bytes())
    }
}

mod hasher;