use salvo::prelude::*;

use common::config;
use common::logging;

use server::app;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    color_eyre::install()?;
    logging::init()?;
    let config = config::Config::init()?;


    let acceptor = TcpListener::new(config.addr()).bind().await;

    let router = app::app_routes(&config).await?;
    Server::new(acceptor).serve(router).await;

    Ok(())
}
