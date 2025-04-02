use badges::{Badge, BadgeType};
use maud::{Markup, html};
use rocket::{Route, State, response::content};

use crate::{
    config::Config,
    hakuna::{self, Welcome},
};

mod badges;
mod header;
mod overview;
mod stat;

pub fn page(markup: Markup) -> Markup {
    html! {
       html  data-theme="retro" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                meta name="description" content="Jobs";
                ({frontend::resources()})
                ({title("Matata")})
            }

            body {
                (markup)
        }
       }
    }
}

fn title(title: impl Into<String>) -> Markup {
    html! {
    title { ({title.into()}) }
    }
}

pub mod frontend {
    use maud::{Markup, PreEscaped, html};

    const HTMX: &str = r#"<script src="/_assets/htmx.js"></script>"#;
    const DAISY: &str = r#"<link  href="/_assets/daisy.css" rel="stylesheet" type="text/css">"#;
    const TAIL: &str = r#"<script src="/_assets/tail.js"></script>"#;
    const DAISY_THEMES: &str =
        r#"<link  href="/_assets/themes.css" rel="stylesheet" type="text/css">"#;

    pub fn resources() -> Markup {
        html! {
        (PreEscaped(HTMX))
        (PreEscaped(TAIL))
        (PreEscaped(DAISY))
        (PreEscaped(DAISY_THEMES))
        }
    }
}

#[get("/")]
pub async fn body(config: &State<Config>) -> content::RawHtml<String> {
    let (badge, body) = is_healthy(config).await;
    let welcome = hakuna::overview(config.hakuna_token()).await.unwrap();
    content::RawHtml(page(body_m(badge, body, welcome)).into_string())
}

fn body_m(health_badge: Badge, title: String, w: Welcome) -> Markup {
    html! {
    body {
         header {
             (header::header(health_badge, title))
         }
         main id="main_target"{

            div id="main" {

                div class="grid grid-cols-1 gap-4" {
                    div class="card shadow-lg" {
                        div class="card-body" {
                            (w.render())
                        }

            }
                }
            }

         }

        }
    }
}

pub fn api() -> Vec<Route> {
    routes![body, health_chek]
}

#[get("/ui/health")]
pub async fn health_chek(config: &State<Config>) -> content::RawHtml<String> {
    let (badge, body) = is_healthy(config).await;
    content::RawHtml(health_button(badge, body).into_string())
}

pub async fn is_healthy(config: &Config) -> (Badge, String) {
    match hakuna::health(config.hakuna_token()).await {
        Ok((m, b)) => (Badge::new(BadgeType::Success(m)), b),
        Err(e) => (Badge::new(BadgeType::Error("Error".to_string())), e),
    }
}

pub fn health_button(health_badge: Badge, title: String) -> Markup {
    html! {
        button
           hx-get="/ui/health"
           hx-swap="outerHTML"
           class="btn btn-sm"
           title=(title)
        {

            "Hakuna"
            (health_badge.render())
        }
    }
}
