use salvo::prelude::*;

pub fn health_check_route() -> Router {
    Router::with_path("health_check").get(health_check)
}

#[handler]
async fn health_check() -> eyre::Result<&'static str> {
    Ok("Health Check OK")
}
