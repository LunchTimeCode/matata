use rocket::{Route, State};

use crate::{config::Config, hakuna};

#[get("/healthz")]
pub async fn health(config: &State<Config>) -> Result<String, String> {
    hakuna::health(config.hakuna_token()).await?;

    Ok("ok".to_string())
}

pub fn api() -> Vec<Route> {
    routes![health]
}
