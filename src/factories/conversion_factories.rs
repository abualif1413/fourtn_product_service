use crate::models::conversion_models::{ConversionEntity, ConversionRequest};

pub struct ConversionFactory {}

impl ConversionFactory {
    pub fn request_to_entity(request: ConversionRequest) -> ConversionEntity {
        ConversionEntity {
            id: None,
            goods_id: request.goods_id,
            unit: request.unit,
            conversion: request.conversion,
            created_at: None,
            updated_at: None,
        }
    }
}
