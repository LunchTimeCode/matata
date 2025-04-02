use serde::{Deserialize, Serialize};

pub async fn health(token: &str) -> Result<(String, String), String> {
    let url = "https://app.hakuna.ch/api/v1/ping";
    let client = reqwest::Client::new();

    let response = client
        .get(url)
        .header("X-Auth-Token", token)
        .header("Host", "app.hakuna.ch")
        .send()
        .await
        .map_err(|e| e.to_string())?;

    println!("Status: {}", response.status());
    let body = response.text().await.map_err(|e| e.to_string())?;

    Ok(("healthy".to_string(), body))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Welcome {
    overtime: String,
    overtime_in_seconds: i64,
    vacation: Vacation,
}

impl Welcome {
    pub fn overtime(&self) -> &str {
        &self.overtime
    }

    pub fn overtime_in_seconds(&self) -> i64 {
        self.overtime_in_seconds
    }

    pub fn vacation(&self) -> &Vacation {
        &self.vacation
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Vacation {
    redeemed_days: f64,
    remaining_days: f64,
}

impl Vacation {
    pub fn redeemed_days(&self) -> f64 {
        self.redeemed_days
    }

    pub fn remaining_days(&self) -> f64 {
        self.remaining_days
    }
}

pub async fn overview(token: &str) -> Result<Welcome, String> {
    let url = "https://app.hakuna.ch/api/v1/overview";
    let client = reqwest::Client::new();

    let response = client
        .get(url)
        .header("X-Auth-Token", token)
        .header("Host", "app.hakuna.ch")
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let body = response.text().await.map_err(|e| e.to_string())?;
    let res = serde_json::from_str::<Welcome>(&body).map_err(|e| e.to_string())?;

    Ok(res)
}
