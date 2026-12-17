use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow)]
pub struct GoodsEntity {
    pub id: Option<Uuid>,
    pub name: String,
    pub brand: String,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GoodsRequest {
    pub name: String,
    pub brand: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GoodsInitialRequest {
    pub name: String,
    pub brand: String,
    pub unit: String,
    pub conversion: Option<rust_decimal::Decimal>,
}
