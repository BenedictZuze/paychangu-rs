use crate::models::payout::Payout;
use crate::paychangu_client::PayChanguClient;
use crate::utils::http::{ApiError, handle_response};
use serde_json::Value;

#[derive(Clone)]
pub struct PayoutService {
    pub client: PayChanguClient,
}

impl PayoutService {
    pub async fn get_operators(&self) -> Result<Value, ApiError> {
        let url = format!("{}/mobile-money/", self.client.base_url);
        let response = self
            .client
            .client
            .get(&url)
            .headers(self.client.headers.clone())
            .send()
            .await?;

        handle_response(response).await
    }

    pub async fn initiate_payout(&self, payout: &Payout) -> Result<Value, ApiError> {
        let url = format!("{}/mobile-money/payouts/initialize", self.client.base_url);
        let response = self
            .client
            .client
            .post(&url)
            .headers(self.client.headers.clone())
            .json(payout)
            .send()
            .await?;

        handle_response(response).await
    }

    pub async fn fetch_transfer(&self, charge_id: &str) -> Result<Value, ApiError> {
        let url = format!(
            "{}/mobile-money/payments/{}/details",
            self.client.base_url, charge_id
        );
        let response = self
            .client
            .client
            .get(&url)
            .headers(self.client.headers.clone())
            .send()
            .await?;

        handle_response(response).await
    }
}
