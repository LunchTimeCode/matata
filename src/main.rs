#[macro_use]
extern crate rocket;

mod assets;
mod config;
mod hakuna;
mod health;
mod mount;
mod view;

#[launch]
async fn rocket() -> _ {
    let c = config::Config::from_env();

    let rocket = rocket::build();

    mount::mount(rocket, c).await
}
