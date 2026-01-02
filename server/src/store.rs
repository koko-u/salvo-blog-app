use common::config;

use crate::repositories;

#[derive(Debug, Clone, derive_more::Deref)]
pub struct DbStore {
    #[deref]
    pool: sqlx::PgPool,
}

impl DbStore {
    pub async fn init(config: &config::Config) -> eyre::Result<Self> {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(std::time::Duration::from_secs(5))
            .after_connect(|conn, _meta| {
                Box::pin(async move {
                    let version = sqlx::query_scalar!(r#"select version()"#)
                        .fetch_one(conn)
                        .await?;
                    tracing::info!(version);
                    Ok(())
                })
            })
            .connect(config.database_url())
            .await?;

        Ok(Self { pool })
    }

    // pub fn users(&self) -> repositories::UsersRepository {
    //     self.clone().into()
    // }

    // pub fn categories(&self) -> repositories::CategoryRepository {
    //     self.clone().into()
    // }
    //
    // pub fn videos(&self) -> repositories::VideoRepository {
    //     self.clone().into()
    // }
}
