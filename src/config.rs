use dotenvy::dotenv;
use std::env;

#[allow(unused)]
pub struct Config {
    port: u16,
    address: String,
    hakuna_token: String,
}

#[allow(unused)]
impl Config {
    pub fn from_env() -> Self {
        dotenv().expect(".env file not found");

        let hakuna_token =
            env::var("HAKUNA_TOKEN").expect("Set Hakuna Token: HAKUNA_TOKEN=1223482");

        Self {
            hakuna_token,
            port: 9999,
            address: "0.0.0.0".to_string(),
        }
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn address(&self) -> &str {
        &self.address
    }

    pub fn hakuna_token(&self) -> &str {
        &self.hakuna_token
    }
}
