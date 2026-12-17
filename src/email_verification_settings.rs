use serde::*;

service_sdk::macros::use_my_no_sql_entity!();

/// PROP25-2928 Email verification settings, edited in the back office and read by the trader
/// credentials service when used. Unset = not configured.
#[my_no_sql_entity("email-verification-settings")]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct EmailVerificationSettingsMyNoSqlEntity {
    /// Lifetime of a confirmation link, applied when the link is issued; also shown in the email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_lifetime_minutes: Option<u32>,
    /// Minimum time between two resend requests of one client.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resend_cooldown_seconds: Option<u32>,
    /// Resend requests allowed per client within 24 hours.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resend_daily_limit: Option<u32>,
}

impl EmailVerificationSettingsMyNoSqlEntity {
    pub fn generate_partition_key() -> &'static str {
        "*"
    }

    pub fn generate_row_key() -> &'static str {
        "settings"
    }
}
