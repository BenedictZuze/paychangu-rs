use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Payout {
    pub amount: i32,
    pub currency: String,
    pub mobile_number: String,
    pub network: String,
    pub reference: String,
    pub callback_url: Option<String>,
}

impl Payout {
    pub fn new(
        amount: i32,
        currency: impl Into<String>,
        mobile_number: impl Into<String>,
        network: impl Into<String>,
        reference: impl Into<String>,
        callback_url: Option<impl Into<String>>,
    ) -> Self {
        Self {
            amount,
            currency: currency.into(),
            mobile_number: mobile_number.into(),
            network: network.into(),
            reference: reference.into(),
            callback_url: callback_url.map(Into::into),
        }
    }

    pub fn to_map(&self) -> serde_json::Value {
        serde_json::json!({
            "amount": self.amount,
            "currency": self.currency,
            "mobile_number": self.mobile_number,
            "network": self.network,
            "reference": self.reference,
            "callback_url": self.callback_url,
        })
    }
}
