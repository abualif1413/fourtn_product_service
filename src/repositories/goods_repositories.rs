use sqlx::PgPool;
use uuid::Uuid;

use crate::{factories::goods_factories::pg_row_to_entity, models::goods_models::GoodsEntity};

pub async fn find_goods(pool: &PgPool, goods_id: Uuid) -> Result<GoodsEntity, sqlx::Error> {
    let goods = sqlx::query(
        r#"
        SELECT id, name, brand, created_at, updated_at
        FROM goods
        WHERE id = $1;
    "#,
    )
    .bind(goods_id)
    .fetch_one(pool)
    .await?;

    Ok(pg_row_to_entity(goods))
}

pub async fn insert_goods(
    pool: &PgPool,
    goods_entity: GoodsEntity,
) -> Result<GoodsEntity, sqlx::Error> {
    let inserted_goods = sqlx::query(
        r#"
    INSERT INTO goods (name, brand)
    VALUES ($1, $2)
    RETURNING id, name, brand, created_at, updated_at
  "#,
    )
    .bind(&goods_entity.name)
    .bind(&goods_entity.brand)
    .fetch_one(pool)
    .await?;

    Ok(pg_row_to_entity(inserted_goods))
}

pub async fn update_goods(
    pool: &PgPool,
    goods_entity: GoodsEntity,
) -> Result<GoodsEntity, sqlx::Error> {
    let updated_goods = sqlx::query(
        r#"
          UPDATE goods
        SET name = $1,
            brand = $2,
            updated_at = now()
        WHERE id = $3
        RETURNING id, name, brand, created_at, updated_at;
  "#,
    )
    .bind(&goods_entity.name)
    .bind(&goods_entity.brand)
    .bind(&goods_entity.id)
    .fetch_one(pool)
    .await?;

    Ok(pg_row_to_entity(updated_goods))
}

pub async fn delete_goods(pool: &PgPool, goods_id: Uuid) -> Result<GoodsEntity, sqlx::Error> {
    let deleted_goods = sqlx::query(
        r#"
    DELETE FROM goods
    WHERE id = $1
    RETURNING id, name, brand, created_at, updated_at;
  "#,
    )
    .bind(goods_id)
    .fetch_one(pool)
    .await?;

    Ok(pg_row_to_entity(deleted_goods))
}
