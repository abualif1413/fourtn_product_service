use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize, Serialize, sqlx::FromRow)]
pub struct ConversionEntity {
    pub id: Option<Uuid>,
    pub goods_id: Uuid,
    pub unit: String,
    pub conversion: Decimal,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ConversionRequest {
    pub goods_id: Uuid,
    pub unit: String,
    pub conversion: Decimal,
}
