use rocket::{Build, Rocket};

use crate::config::Config;
use crate::health;
use crate::{assets, view};

pub async fn mount(rocket: Rocket<Build>, c: Config) -> Rocket<Build> {
    let asset_routes = assets::api();
    let base_routes = view::api();
    let health = health::api();
    rocket
        .mount("/_assets", asset_routes)
        .mount("/", base_routes.clone())
        .mount("/dashboard", base_routes)
        .mount("/", health)
        .manage(c)
}
