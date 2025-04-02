use maud::{Markup, html};

pub struct Stat {
    name: String,
    value: String,
    value_type: String,
}

impl Stat {
    pub fn new(name: &str, value: &str, value_type: &str) -> Self {
        Self {
            name: name.to_string(),
            value: value.to_string(),
            value_type: value_type.to_string(),
        }
    }

    pub fn render(&self) -> Markup {
        html! {
            div class="stats shadow" {
                  div class="stat place-items-center" {
                      div class="stat-title" {
                          (self.name)
                      }
                      div class="stat-value" {
                            (self.value)
                            " "
                            (self.value_type)
                      }
                  }
              }
        }
    }
}
