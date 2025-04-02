use maud::{Markup, html};

#[allow(unused)]
pub enum BadgeType {
    Success(String),
    Warning(String),
    Error(String),
    Info(String),
}

impl BadgeType {
    pub fn class(&self) -> &str {
        match self {
            BadgeType::Success(_) => "badge-success",
            BadgeType::Warning(_) => "badge-warning",
            BadgeType::Error(_) => "badge-error",
            BadgeType::Info(_) => "badge-info",
        }
    }

    pub fn message(&self) -> &str {
        match self {
            BadgeType::Success(m) => m,
            BadgeType::Warning(m) => m,
            BadgeType::Error(m) => m,
            BadgeType::Info(m) => m,
        }
    }
}

pub struct Badge {
    ttype: BadgeType,
}

impl Badge {
    pub fn new(ttype: BadgeType) -> Self {
        Self { ttype }
    }

    pub fn render(&self) -> Markup {
        html! {
            div ."badge badge-sm" .(self.ttype.class()) {
                (self.ttype.message())
            }
        }
    }
}
