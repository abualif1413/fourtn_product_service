use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::models::conversion_models::ConversionEntity;

#[derive(Clone)]
pub struct ConversionRepository {
    pool: PgPool,
}

impl ConversionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_by_id(&self, conversion_id: &Uuid) -> Result<ConversionEntity, sqlx::Error> {
        let query = sqlx::query(
            r#"
      SELECT id, goods_id, unit, conversion, created_at, updated_at
    FROM conversion
    WHERE id = $1;
      "#,
        )
        .bind(conversion_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(ConversionEntity::from_row(&query)?)
    }

    pub async fn get_by_goods_id(
        &self,
        goods_id: Uuid,
    ) -> Result<Vec<ConversionEntity>, sqlx::Error> {
        let query = sqlx::query(
            r#"
      SELECT id, goods_id, unit, conversion, created_at, updated_at
    FROM conversion
    WHERE goods_id = $1;
      "#,
        )
        .bind(goods_id)
        .fetch_all(&self.pool)
        .await?;

        let entities: Vec<ConversionEntity> = query
            .into_iter()
            .map(|row| ConversionEntity::from_row(&row))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(entities)
    }

    pub async fn insert_conversion(
        &self,
        conversion_entity: ConversionEntity,
        transaction: Option<&mut Transaction<'_, Postgres>>,
    ) -> Result<ConversionEntity, sqlx::Error> {
        let sql_insert = r#"
      INSERT INTO conversion (goods_id, unit, conversion)
    VALUES ($1, $2, $3)
    RETURNING id, goods_id, unit, conversion, created_at, updated_at;
      "#;

        let result = match transaction {
            Some(trx) => {
                sqlx::query(sql_insert)
                    .bind(conversion_entity.goods_id)
                    .bind(conversion_entity.unit)
                    .bind(conversion_entity.conversion)
                    .fetch_one(&mut **trx)
                    .await?
            }
            None => {
                sqlx::query(sql_insert)
                    .bind(conversion_entity.goods_id)
                    .bind(conversion_entity.unit)
                    .bind(conversion_entity.conversion)
                    .fetch_one(&self.pool)
                    .await?
            }
        };

        Ok(ConversionEntity::from_row(&result)?)
    }

    pub async fn update_conversion(
        &self,
        conversion_entity: ConversionEntity,
    ) -> Result<ConversionEntity, sqlx::Error> {
        let query = sqlx::query(
            r#"
    UPDATE conversion
    SET 
        goods_id = $1,
        unit = $2,
        conversion = $3,
        updated_at = now()
    WHERE id = $4
    RETURNING id, goods_id, unit, conversion, created_at, updated_at;
    "#,
        )
        .bind(conversion_entity.goods_id)
        .bind(conversion_entity.unit)
        .bind(conversion_entity.conversion)
        .bind(conversion_entity.id)
        .fetch_one(&self.pool)
        .await?;

        Ok(ConversionEntity::from_row(&query)?)
    }

    pub async fn delete_conversion(
        &self,
        conversion_id: Uuid,
    ) -> Result<ConversionEntity, sqlx::Error> {
        let query = sqlx::query(
            r#"
    DELETE FROM conversion
    WHERE id = $1
    RETURNING id, goods_id, unit, conversion, created_at, updated_at;
    "#,
        )
        .bind(conversion_id)
        .fetch_one(&self.pool)
        .await?;

        Ok(ConversionEntity::from_row(&query)?)
    }
}
