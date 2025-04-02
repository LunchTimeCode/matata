use maud::{Markup, html};

use crate::{hakuna::Welcome, view::stat};

impl Welcome {
    pub fn render(&self) -> Markup {
        let overtime = stat::Stat::new("Overtime", self.overtime(), "h");
        let overtime_in_seconds = stat::Stat::new(
            "Overtime",
            self.overtime_in_seconds().to_string().as_str(),
            "sec",
        );
        let remaining_vac = stat::Stat::new(
            "remaining vacation",
            self.vacation().remaining_days().to_string().as_str(),
            "days",
        );
        let taken_vac = stat::Stat::new(
            "taken vacation",
            self.vacation().redeemed_days().to_string().as_str(),
            "days",
        );
        html! {
            div .flex .gap-4 {
                div .flex .gap-2 {
                    (overtime.render())
                    (overtime_in_seconds.render())
                }

                div .flex .gap-2 {
                    (remaining_vac.render())
                    (taken_vac.render())
                }
            }
        }
    }
}
