use crate::paychangu_client::PayChanguClient;
use crate::utils::http::{ApiError, handle_response};
use serde_json::Value;
use serde_json::json;

#[derive(Clone)]
pub struct AirtimeService {
    pub client: PayChanguClient,
}

impl AirtimeService {
    pub async fn get_operators(&self) -> Result<Value, ApiError> {
        let url = format!("{}/bill_payment/get-operators", self.client.base_url);
        let response = self
            .client
            .client
            .get(&url)
            .headers(self.client.headers.clone())
            .send()
            .await?;

        handle_response(response).await
    }

    pub async fn create_bill(
        &self,
        amount: i32,
        phone_number: &str,
        operator_id: &str,
    ) -> Result<Value, ApiError> {
        let url = format!("{}/bill_payment/create", self.client.base_url);
        let payload = json!({
            "amount": amount,
            "phone_number": phone_number,
            "operator_id": operator_id,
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
}
