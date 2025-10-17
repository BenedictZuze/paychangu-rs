use reqwest::Response;
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("HTTP error: {0}")]
    HttpError(String),

    #[error("Invalid JSON response from the API")]
    InvalidJson(#[from] serde_json::Error),

    #[error("Request error: {0}")]
    RequestError(#[from] reqwest::Error),
}

pub async fn handle_response(response: Response) -> Result<Value, ApiError> {
    if let Err(err) = response.error_for_status_ref() {
        return Err(ApiError::HttpError(err.to_string()));
    }

    let json: Value = response.json().await.map_err(ApiError::RequestError)?;
    Ok(json)
}
