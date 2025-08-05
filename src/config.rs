#[derive(Debug, Clone)]
pub struct BackpackClientConfig {
    /**
     * base64 encoded public key
     */
    pub public_key: String,
    /**
     * base64 encoded private key
     */
    pub private_key: String,
}
