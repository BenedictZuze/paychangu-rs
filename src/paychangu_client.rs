use reqwest::Client;
use serde_json::Value;
use std::string::String;
use std::sync::Arc;

use crate::models::payment::Payment;
use crate::services::airtime_service::AirtimeService;
use crate::services::direct_charge_service::DirectChargeService;
use crate::services::payout_service::PayoutService;
use crate::utils::http::ApiError;
use crate::utils::http::handle_response;

#[derive(Clone)]
pub struct PayChanguClient {
    pub base_url: String,
    pub secret_key: String,
    pub headers: reqwest::header::HeaderMap,
    pub client: Arc<Client>,
}

impl PayChanguClient {
    pub fn new(secret_key: impl Into<String>) -> Self {
        let secret_key = secret_key.into();
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("Accept", "application/json".parse().unwrap());
        headers.insert(
            "Authorization",
            format!("Bearer {}", &secret_key).parse().unwrap(),
        );

        Self {
            base_url: "https://api.paychangu.com".to_string(),
            secret_key: secret_key.into(),
            headers,
            client: Arc::new(Client::new()),
        }
    }

    pub async fn initiate_transaction(&self, payment: &Payment) -> Result<Value, ApiError> {
        let url = format!("{}/payment", self.base_url);
        let response = self
            .client
            .post(&url)
            .headers(self.headers.clone())
            .json(payment)
            .send()
            .await?;

        handle_response(response).await
    }

    pub async fn verify_transaction(&self, tx_ref: &str) -> Result<Value, ApiError> {
        let url = format!("{}/verify-payment/{}", self.base_url, tx_ref);
        let response = self
            .client
            .get(&url)
            .headers(self.headers.clone())
            .send()
            .await?;

        handle_response(response).await
    }

    pub fn payout_service(&self) -> PayoutService {
        PayoutService {
            client: self.clone(),
        }
    }

    pub fn airtime_service(&self) -> AirtimeService {
        AirtimeService {
            client: self.clone(),
        }
    }

    pub fn direct_charge_service(&self) -> DirectChargeService {
        DirectChargeService {
            client: self.clone(),
        }
    }
}
