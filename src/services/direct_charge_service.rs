use crate::paychangu_client::PayChanguClient;
use crate::utils::http::{ApiError, handle_response};
use serde_json::Value;
use serde_json::json;

#[derive(Clone)]
pub struct DirectChargeService {
    pub client: PayChanguClient,
}

impl DirectChargeService {
    pub async fn get_supported_operators(&self) -> Result<Value, ApiError> {
        let url = format!("{}/mobile-money", self.client.base_url);
        let response = self
            .client
            .client
            .get(&url)
            .headers(self.client.headers.clone())
            .send()
            .await?;

        handle_response(response).await
    }

    pub async fn initialize_payment(
        &self,
        mobile: &str,
        mobile_money_operator_ref_id: &str,
        amount: &str,
        charge_id: &str,
        email: Option<&str>,
        first_name: Option<&str>,
        last_name: Option<&str>,
    ) -> Result<Value, ApiError> {
        let url = format!("{}/mobile-money/payments/initialize", self.client.base_url);
        let payload = json!({
            "mobile": mobile,
            "mobile_money_operator_ref_id": mobile_money_operator_ref_id,
            "amount": amount,
            "charge_id": charge_id,
            "email": email,
            "first_name": first_name,
            "last_name": last_name,
        });

        let response = self
            .client
            .client
            .post(&url)
            .headers(self.client.headers.clone())
            .json(&payload)
            .send()
            .await?;

        handle_response(response).await
    }

    pub async fn verify_charge(&self, charge_id: &str) -> Result<Value, ApiError> {
        let url = format!(
            "{}/mobile-money/payments/{}/verify",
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

    pub async fn get_charge_details(&self, charge_id: &str) -> Result<Value, ApiError> {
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
