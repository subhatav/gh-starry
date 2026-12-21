pub mod auth;
pub mod client;
pub mod queries;

pub use auth::{AuthError, resolve_token};
pub use client::{GitHubClient, GitHubError};
