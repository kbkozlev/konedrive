//! The public Microsoft registration bundled in this build. Release packaging can
//! replace these defaults once for every installation; config.toml still overrides them.

use konedrive_graph::oauth::Tenant;

/// This fork's shared Microsoft registration. A public client ID is not a secret.
pub const DEFAULT_CLIENT_ID: &str = "14d9d866-f91d-497d-a1f5-ed1f80c9329a";

/// Personal, work and school accounts, matching this registration's supported audiences.
pub const DEFAULT_OAUTH_TENANT: Tenant = Tenant::Common;
