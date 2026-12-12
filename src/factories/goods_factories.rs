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
