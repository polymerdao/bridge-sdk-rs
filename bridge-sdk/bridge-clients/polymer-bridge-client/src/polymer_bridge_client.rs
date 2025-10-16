use bridge_connector_common::result::{BridgeSdkError, Result};
use derive_builder::Builder;

#[derive(Debug, serde::Deserialize)]
struct PolymerApiResponse {
    proof: String,
}

/// `PolymerBridgeClient` is a client for interacting with the Polymer Prove API
#[derive(Builder, Default, Clone)]
pub struct PolymerBridgeClient {
    #[doc = r"Polymer Prove API endpoint. Required for retrieving proofs"]
    pub endpoint: Option<String>,
}

impl PolymerBridgeClient {
    /// Creates an empty instance of the bridging client. Property values can be set separately depending on the required use case.
    pub fn new() -> Self {
        Self::default()
    }

    /// Get proof for a specific transaction and log index
    ///
    /// # Arguments
    /// * `chain_id` - The chain ID where the transaction occurred
    /// * `tx_hash` - The transaction hash (with or without 0x prefix)
    /// * `log_index` - The log index within the transaction
    ///
    /// # Returns
    /// * `Result<Vec<u8>>` - The proof bytes
    pub async fn get_proof_by_tx_hash(
        &self,
        chain_id: u64,
        tx_hash: String,
        log_index: u64,
    ) -> Result<Vec<u8>> {
        let endpoint = self.endpoint()?;
        let sanitized_endpoint = endpoint.trim_end_matches('/');

        // Remove 0x prefix if present
        let clean_tx_hash = tx_hash.strip_prefix("0x").unwrap_or(&tx_hash);

        let url = format!(
            "{sanitized_endpoint}/prove/{chain_id}/{clean_tx_hash}/{log_index}"
        );

        let response = reqwest::get(&url)
            .await
            .map_err(|err| BridgeSdkError::PolymerClientError(format!(
                "Failed to fetch proof from Polymer API: {}", err
            )))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_body = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
            return Err(BridgeSdkError::PolymerClientError(format!(
                "Polymer API returned error status {}: {}", status, error_body
            )));
        }

        let polymer_response = response
            .json::<PolymerApiResponse>()
            .await
            .map_err(|err| BridgeSdkError::PolymerClientError(format!(
                "Failed to parse Polymer API response: {}", err
            )))?;

        // Decode hex proof (with or without 0x prefix)
        let clean_proof = polymer_response.proof.strip_prefix("0x").unwrap_or(&polymer_response.proof);
        let proof_bytes = hex::decode(clean_proof)
            .map_err(|err| BridgeSdkError::PolymerClientError(format!(
                "Failed to decode proof hex: {}", err
            )))?;

        Ok(proof_bytes)
    }

    fn endpoint(&self) -> Result<&str> {
        Ok(self.endpoint.as_ref().ok_or(BridgeSdkError::ConfigError(
            "Polymer api endpoint is not set".to_string(),
        ))?)
    }
}
