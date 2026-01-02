use salvo::prelude::*;

pub fn static_route() -> Router {
    let static_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/static");
    Router::with_path("static/{**}").get(StaticDir::new(static_dir))
}