use axum::{
    Json, extract::{Path, State, rejection::{JsonRejection}}, response::IntoResponse,
};
use serde_json::json;
use uuid::Uuid;

use crate::{
    factories::{goods_factories::GoodsFactory, http_factories::http_response}, models::{
        goods_models::{GoodsInitialRequest, GoodsRequest}, http_models::ApiStatus,
    }, state::AppState,
};

pub async fn get_goods(State(state): State<AppState>, Path(id): Path<Uuid>) -> impl IntoResponse {
    let get_goods = match state.goods_repository.find_goods(&id).await {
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

    http_response(ApiStatus::Ok, "Goods found", json!(get_goods)).into_response()
}

pub async fn find_all_goods(State(state): State<AppState>) -> impl IntoResponse {
    let goods = match state.goods_repository.find_all().await {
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

    http_response(ApiStatus::Ok, "Goods found", goods).into_response()
}

pub async fn add_goods(
    State(state): State<AppState>,
    payload: Result<Json<GoodsRequest>, JsonRejection>,
) -> impl IntoResponse {
    let request = match payload {
        Ok(Json(data)) => data,
        Err(rejection) => {
            return http_response(
                ApiStatus::RequestPayloadError,
                &rejection.to_string(),
                json!({}),
            )
            .into_response();
        }
    };

    let new_goods = match state
        .goods_repository
        .insert_goods(GoodsFactory::request_to_entity(request), None)
        .await
    {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(ApiStatus::DBError, &rejection.to_string(), json!({}))
                .into_response();
        }
    };

    return http_response(ApiStatus::Ok, "Goods has been added", new_goods).into_response();
}

/// ### Add goods for initial data
/// Complete with unit and initial price after purchase
///
/// unit inputed is considered as default conversion
pub async fn add_goods_initial(
    State(state): State<AppState>,
    payload: Result<Json<GoodsInitialRequest>, JsonRejection>,
) -> impl IntoResponse {
    let request = match payload {
        Ok(Json(data)) => data,
        Err(rejection) => {
            return http_response(
                ApiStatus::RequestPayloadError,
                &rejection.to_string(),
                json!({}),
            )
            .into_response();
        }
    };

    let (goods_entity, mut conversion_entity) = GoodsFactory::initial_request_to_entity(request);

    let mut tx = match state.db.begin().await {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(
                ApiStatus::DBError,
                &rejection.to_string(),
                json!({}),
            )
            .into_response()
        }
    };

    let new_goods = match state.goods_repository.insert_goods(goods_entity, Some(&mut tx)).await {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(ApiStatus::DBError, &rejection.to_string(), json!({}))
                .into_response();
        }
    };

    conversion_entity.goods_id = match new_goods.id {
        Some(id) => id,
        None => {
            return http_response(ApiStatus::DBError, "Failed to create goods id when adding goods data", json!({}))
                .into_response();
        }
    };

    let new_conversion = match state.conversion_repository.insert_conversion(conversion_entity, Some(&mut tx)).await {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(ApiStatus::DBError, &rejection.to_string(), json!({}))
                .into_response();
        }
    };

    match tx.commit().await {
        Ok(()) => {
            return http_response(ApiStatus::Ok, "Goods has been added", json!({"new_goods": new_goods, "new_conversion": new_conversion})).into_response();
        },
        Err(rejection) => {
            return http_response(ApiStatus::DBError, &rejection.to_string(), json!({}))
                .into_response();
        }
    };

    
}

pub async fn edit_goods(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    payload: Result<Json<GoodsRequest>, JsonRejection>,
) -> impl IntoResponse {
    let request = match payload {
        Ok(Json(data)) => GoodsFactory::request_to_entity(data),
        Err(rejection) => {
            return http_response(
                ApiStatus::RequestPayloadError,
                &rejection.to_string(),
                json!({}),
            )
            .into_response();
        }
    };

    let mut get_goods = match state.goods_repository.find_goods(&id).await {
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

    get_goods.name = request.name;
    get_goods.brand = request.brand;

    let updated_goods = match state.goods_repository.update_goods(get_goods).await {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(ApiStatus::DBError, &rejection.to_string(), json!({}))
                .into_response();
        }
    };

    http_response(
        ApiStatus::Ok,
        "Goods has been updated",
        json!(updated_goods),
    )
    .into_response()
}

pub async fn remove_goods(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    let deleted_goods = match state.goods_repository.delete_goods(id).await {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(ApiStatus::DBError, &rejection.to_string(), json!({}))
                .into_response();
        }
    };

    http_response(
        ApiStatus::Ok,
        "Goods has been deleted",
        json!(deleted_goods),
    )
    .into_response()
}
