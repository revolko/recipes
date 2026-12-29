use diesel_async::{
    pooled_connection::deadpool::{Object, Pool, PoolError},
    AsyncPgConnection,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use std::sync::Arc;
use utoipa::ToSchema;

pub async fn get_connection(
    pool: Arc<Pool<AsyncPgConnection>>,
) -> Result<Object<AsyncPgConnection>, PoolError> {
    return pool.get().await;
}

#[derive(Debug, Deserialize, ToSchema, Serialize)]
#[serde(untagged)]
pub enum Number {
    Integer(i64),
    Decimal(Decimal),
}

impl Into<bigdecimal::BigDecimal> for &Number {
    fn into(self) -> bigdecimal::BigDecimal {
        match self {
            Number::Integer(integer) => bigdecimal::BigDecimal::from(integer),
            Number::Decimal(decimal) => {
                bigdecimal::BigDecimal::from_str(&decimal.to_string()).unwrap()
            }
        }
    }
}
