//! A `ResourceID` in Postgres, through `sqlx`: stored and read as a `VARCHAR`.
//!
//! Behind the `sqlx` feature, which is on by default. A program that only makes, reads
//! and prints identifiers turns it off, and does not build a database driver.

use std::str::FromStr;

use sqlx::postgres::{PgArgumentBuffer, PgTypeInfo, PgValueRef};
use sqlx::{Decode, Encode, Postgres, Type};

use crate::ResourceID;

impl Type<Postgres> for ResourceID {
    fn type_info() -> PgTypeInfo {
        PgTypeInfo::with_name("VARCHAR")
    }

    fn compatible(ty: &PgTypeInfo) -> bool {
        *ty == PgTypeInfo::with_name("VARCHAR")
    }
}

impl Encode<'_, Postgres> for ResourceID {
    fn encode_by_ref(
        &self,
        buf: &mut PgArgumentBuffer,
    ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
        let value = self.to_string();
        buf.extend_from_slice(value.as_bytes());
        Ok(sqlx::encode::IsNull::No)
    }
}

impl<'r> Decode<'r, Postgres> for ResourceID {
    fn decode(value: PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let str_value = value.as_str()?;
        ResourceID::from_str(str_value).map_err(|e| e.into())
    }
}
