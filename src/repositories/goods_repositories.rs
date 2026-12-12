use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::models::goods_models::GoodsEntity;

#[derive(Clone)]
pub struct GoodsRepository {
    pool: PgPool,
}

impl GoodsRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_goods(&self, goods_id: Uuid) -> Result<GoodsEntity, sqlx::Error> {
        let goods = sqlx::query(
            r#"
            SELECT id, name, brand, created_at, updated_at
            FROM goods
            WHERE id = $1;
        "#,
        )
        .bind(goods_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(GoodsEntity::from_row(&goods)?)
    }

    pub async fn insert_goods(
        &self,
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
        .fetch_one(&self.pool)
        .await?;

        Ok(GoodsEntity::from_row(&inserted_goods)?)
    }

    pub async fn update_goods(
        &self,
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
        .fetch_one(&self.pool)
        .await?;

        Ok(GoodsEntity::from_row(&updated_goods)?)
    }

    pub async fn delete_goods(&self, goods_id: Uuid) -> Result<GoodsEntity, sqlx::Error> {
        let deleted_goods = sqlx::query(
            r#"
        DELETE FROM goods
        WHERE id = $1
        RETURNING id, name, brand, created_at, updated_at;
      "#,
        )
        .bind(goods_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(GoodsEntity::from_row(&deleted_goods)?)
    }
}
