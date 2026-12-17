use rust_decimal::Decimal;

use crate::{
    app_lib::utils::random_uuid,
    models::{
        conversion_models::ConversionEntity,
        goods_models::{GoodsEntity, GoodsInitialRequest, GoodsRequest},
    },
};

pub struct GoodsFactory {}

impl GoodsFactory {
    pub fn request_to_entity(request: GoodsRequest) -> GoodsEntity {
        GoodsEntity {
            id: None,
            name: request.name.clone(),
            brand: request.brand.clone(),
            created_at: None,
            updated_at: None,
        }
    }

    pub fn initial_request_to_entity(
        request: GoodsInitialRequest,
    ) -> (GoodsEntity, ConversionEntity) {
        (
            GoodsEntity {
                id: None,
                name: request.name.clone(),
                brand: request.brand.clone(),
                created_at: None,
                updated_at: None,
            },
            ConversionEntity {
                id: None,
                goods_id: random_uuid(),
                unit: request.unit,
                conversion: match request.conversion {
                    Some(data) => data,
                    None => Decimal::from(1),
                },
                created_at: None,
                updated_at: None,
            },
        )
    }
}
