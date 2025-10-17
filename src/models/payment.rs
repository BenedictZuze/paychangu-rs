use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Payment {
    pub amount: i32,
    pub currency: String,
    pub email: Option<String>,
    pub first_name: String,
    pub last_name: Option<String>,
    pub callback_url: String,
    pub return_url: String,
    pub tx_ref: String,
    pub customization: Option<HashMap<String, serde_json::Value>>,
    pub meta: Option<HashMap<String, serde_json::Value>>,
}

impl Payment {
    pub fn new(
        amount: i32,
        currency: impl Into<String>,
        email: Option<impl Into<String>>,
        first_name: impl Into<String>,
        last_name: Option<impl Into<String>>,
        callback_url: impl Into<String>,
        return_url: impl Into<String>,
        tx_ref: impl Into<String>,
        customization: Option<HashMap<String, serde_json::Value>>,
        meta: Option<HashMap<String, serde_json::Value>>,
    ) -> Self {
        Self {
            amount,
            currency: currency.into(),
            email: email.map(Into::into),
            first_name: first_name.into(),
            last_name: last_name.map(Into::into),
            callback_url: callback_url.into(),
            return_url: return_url.into(),
            tx_ref: tx_ref.into(),
            customization,
            meta,
        }
    }

    pub fn to_map(&self) -> serde_json::Value {
        serde_json::json!({
            "amount": self.amount,
            "currency": self.currency,
            "email": self.email,
            "first_name": self.first_name,
            "last_name": self.last_name,
            "callback_url": self.callback_url,
            "return_url": self.return_url,
            "tx_ref": self.tx_ref,
            "customization": self.customization,
            "meta": self.meta,
        })
    }
}
