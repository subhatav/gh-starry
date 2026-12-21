pub mod auth;
pub mod client;
pub mod queries;

pub use auth::{resolve_token, AuthError};
pub use client::{GitHubClient, GitHubError};
