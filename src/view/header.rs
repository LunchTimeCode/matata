use maud::{Markup, html};

use super::badges::Badge;

struct NavBarMenu {
    title: String,
    items: Vec<Markup>,
}

#[allow(unused)]
impl NavBarMenu {
    pub fn new(title: String, items: Vec<Markup>) -> Self {
        Self { title, items }
    }

    #[allow(unused)]
    pub fn render(&self) -> Markup {
        html! {
           details {
               summary {
                   (self.title)
               }
               ul."bg-base-100 rounded-t-none p-2" {
                   @for item in &self.items {
                       li {
                           (item)
                       }
                   }
               }
           }
        }
    }
}

pub struct Navbar {
    title: String,
    title_items: Vec<Markup>,
    items: Vec<Markup>,
}

impl Navbar {
    pub fn new(title: String, title_items: Vec<Markup>, items: Vec<Markup>) -> Self {
        Self {
            title,
            title_items,
            items,
        }
    }

    pub fn render(&self) -> Markup {
        html! {
                        div."navbar bg-base-100 shadow-sm" {
                            div."flex-1" {
                                a."btn btn-ghost text-xl" {
                                    (self.title)
                                }
                                ul."menu menu-horizontal px-1" {
                                    @for  item in &self.title_items {
                                        li {
                                            (item)
                                        }
                                }
                                }
                            }
                            div."flex-none" {
                                ul."menu menu-horizontal px-1" {
                                    @for item in &self.items {
                                        li {
                                            (item)
                                        }
                                }
                            }
                        }
                    }

        }
    }
}
pub fn header(health_badge: Badge, title: String) -> Markup {
    let navbar = Navbar::new(
        "Matata".to_string(),
        vec![html! {
            (super::health_button(health_badge, title))
        }],
        vec![html! {
            a href="/dashboard" { "Dashboard" }
        }],
    );

    navbar.render()
}
