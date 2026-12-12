use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    response::IntoResponse,
};
use rust_decimal::Decimal;
use serde_json::json;
use uuid::Uuid;

use crate::{
    factories::{
        conversion_factories::conversion_request_to_entity, http_factories::http_response,
    },
    models::{conversion_models::ConversionRequest, http_models::ApiStatus},
    state::AppState,
};

pub async fn find_conversion(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let conversion = match state.conversion_repository.get_by_id(id).await {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(
                ApiStatus::DBRecordNotFound,
                &rejection.to_string(),
                json!({}),
            )
            .into_response();
        }
    };

    http_response(ApiStatus::Ok, "Conversion found", json!(conversion)).into_response()
}

pub async fn add_conversion(
    State(state): State<AppState>,
    payload: Result<Json<ConversionRequest>, JsonRejection>,
) -> impl IntoResponse {
    let conversion_entity = match payload {
        Ok(Json(data)) => conversion_request_to_entity(data),
        Err(rejection) => {
            return http_response(
                ApiStatus::RequestPayloadError,
                &rejection.to_string(),
                json!({}),
            )
            .into_response();
        }
    };
    let new_conversion = match state
        .conversion_repository
        .insert_conversion(conversion_entity)
        .await
    {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(ApiStatus::DBError, &rejection.to_string(), json!({}))
                .into_response();
        }
    };

    http_response(
        ApiStatus::Ok,
        "Conversion has been added",
        json!(new_conversion),
    )
    .into_response()
}

pub async fn edit_conversion(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    payload: Result<Json<ConversionRequest>, JsonRejection>,
) -> impl IntoResponse {
    let conversion_entity = match payload {
        Ok(Json(data)) => conversion_request_to_entity(data),
        Err(rejection) => {
            return http_response(
                ApiStatus::RequestPayloadError,
                &rejection.to_string(),
                json!({}),
            )
            .into_response();
        }
    };

    let mut current_entity = match state.conversion_repository.get_by_id(id).await {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(
                ApiStatus::DBRecordNotFound,
                &rejection.to_string(),
                json!({}),
            )
            .into_response();
        }
    };

    current_entity.goods_id = conversion_entity.goods_id;
    current_entity.unit = conversion_entity.unit;
    current_entity.conversion = conversion_entity.conversion;

    let updated_entity = match state
        .conversion_repository
        .update_conversion(current_entity)
        .await
    {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(ApiStatus::DBError, &rejection.to_string(), json!({}))
                .into_response();
        }
    };

    http_response(
        ApiStatus::Ok,
        "Conversion has been updated",
        json!(updated_entity),
    )
    .into_response()
}

pub async fn remove_conversion(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let conversion_entity = match state.conversion_repository.get_by_id(id).await {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(
                ApiStatus::DBRecordNotFound,
                &rejection.to_string(),
                json!({}),
            )
            .into_response();
        }
    };

    if conversion_entity.conversion.floor() == Decimal::from(1) {
        return http_response(
            ApiStatus::DBRecordNotFound,
            "Cannot remove main unit. Update to unit that you want and re-calculate conversion of other units",
            json!({}),
        )
        .into_response();
    }

    let deleted_conversion = match state.conversion_repository.delete_conversion(id).await {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(ApiStatus::DBError, &rejection.to_string(), json!({}))
                .into_response();
        }
    };

    http_response(
        ApiStatus::Ok,
        "Conversion has been deleted",
        json!(deleted_conversion),
    )
    .into_response()
}
