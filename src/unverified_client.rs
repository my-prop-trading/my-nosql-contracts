use rust_extensions::StrOrString;
use serde::*;

service_sdk::macros::use_my_no_sql_entity!();

/// PROP25-2928 A client who has not confirmed the email yet. Written only by the trader
/// credentials service: inserted on registration and on an email change, deleted on
/// confirmation. REST APIs read it to refuse the routes closed to unverified clients.
/// No row = verified (clients registered before the release have no row).
#[my_no_sql_entity("unverified-clients")]
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct UnverifiedClientMyNoSqlEntity {
    pub client_id: String,
    /// Unix microseconds.
    pub created_at: i64,
}

impl UnverifiedClientMyNoSqlEntity {
    pub fn generate_partition_key<'s>(client_id: impl Into<StrOrString<'s>>) -> StrOrString<'s> {
        client_id.into()
    }

    pub fn generate_row_key() -> &'static str {
        "unverified"
    }
}
