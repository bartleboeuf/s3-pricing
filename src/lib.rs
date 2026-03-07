//! # S3 Pricing Library
//!
//! A Rust library to calculate AWS S3 operation pricing dynamically using the AWS Pricing API.
//!
//! ## Features
//!
//! - **Storage pricing**: Fetch storage costs per GB/month for any S3 storage class
//! - **Request pricing**: Get Class A (PUT, COPY, POST, LIST) and Class B (GET, etc.) request prices
//! - **Data transfer**: Calculate data transfer costs (to internet or cross-region)
//!
//! ## Usage
//!
//! ```ignore
//! use s3_pricing::S3PricingClient;
//!
//! #[tokio::main]
//! async fn main() -> anyhow::Result<()> {
//!     let client = S3PricingClient::new(None).await?;
//!
//!     // Get storage price
//!     let storage_price = client.get_storage_price("us-east-1", "STANDARD").await?;
//!     println!("Storage: ${} per GB-Mo", storage_price);
//!
//!     // Get request prices
//!     let class_a = client.get_class_a_request_price("us-east-1", "STANDARD").await?;
//!     let class_b = client.get_class_b_request_price("us-east-1", "STANDARD").await?;
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Supported Storage Classes
//!
//! - `STANDARD` - S3 Standard
//! - `STANDARD_IA` - S3 Standard-Infrequent Access
//! - `ONEZONE_IA` - S3 One Zone-Infrequent Access
//! - `INTELLIGENT_TIERING` - S3 Intelligent-Tiering
//! - `GLACIER` / `GLACIER_FLEXIBLE_RETRIEVAL` - Amazon Glacier
//! - `DEEP_ARCHIVE` - Glacier Deep Archive
//! - `GLACIER_IR` / `GLACIER_INSTANT_RETRIEVAL` - Glacier Instant Retrieval
//! - `EXPRESS_ONEZONE` - S3 Express One Zone
//! - `REDUCED_REDUNDANCY` - S3 Reduced Redundancy
//!
//! ## Notes
//!
//! - The AWS Pricing API is only available in `us-east-1` and `ap-south-1` regions
//! - Credentials are resolved from the environment, shared config, or SSO profile

pub mod s3_pricing_client;
