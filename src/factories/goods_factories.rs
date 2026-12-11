use sqlx::Row;
use sqlx::postgres::PgRow;

use crate::models::goods_models::{GoodsEntity, GoodsRequest};

pub fn goods_request_to_entity(request: GoodsRequest) -> GoodsEntity {
    GoodsEntity {
        id: None,
        name: request.name.clone(),
        brand: request.brand.clone(),
        created_at: None,
        updated_at: None,
    }
}

pub fn pg_row_to_entity(pg_row: PgRow) -> GoodsEntity {
    GoodsEntity {
        id: pg_row.get("id"),
        name: pg_row.get("name"),
        brand: pg_row.get("brand"),
        created_at: pg_row.get("created_at"),
        updated_at: pg_row.get("updated_at"),
    }
}
