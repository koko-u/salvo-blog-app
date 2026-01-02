use common::config;
use salvo::prelude::*;

use crate::features;
use crate::store;

pub async fn app_routes(config: &config::Config) -> eyre::Result<Router> {
    let db = store::DbStore::init(config).await?;

    let router = Router::new()
        .hoop(Logger::default())
        .hoop(affix_state::inject(db))
        .push(features::health_check_route())
        .push(features::static_route());

    Ok(router)
}
