use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    response::IntoResponse,
};
use serde_json::json;
use uuid::Uuid;

use crate::{
    factories::{goods_factories::goods_request_to_entity, http_factories::http_response},
    models::{goods_models::GoodsRequest, http_models::ApiStatus},
    repositories::{
        goods_repositories::{delete_goods, find_goods, update_goods},
        insert_goods,
    },
    state::AppState,
};

pub async fn get_goods(State(state): State<AppState>, Path(id): Path<Uuid>) -> impl IntoResponse {
    let get_goods = match find_goods(&state.db, id).await {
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

    let new_goods = match insert_goods(&state.db, goods_request_to_entity(request)).await {
        Ok(data) => data,
        Err(rejection) => {
            return http_response(ApiStatus::DBError, &rejection.to_string(), json!({}))
                .into_response();
        }
    };

    return http_response(ApiStatus::Ok, "Goods has been added", new_goods).into_response();
}

pub async fn edit_goods(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    payload: Result<Json<GoodsRequest>, JsonRejection>,
) -> impl IntoResponse {
    let request = match payload {
        Ok(Json(data)) => goods_request_to_entity(data),
        Err(rejection) => {
            return http_response(
                ApiStatus::RequestPayloadError,
                &rejection.to_string(),
                json!({}),
            )
            .into_response();
        }
    };

    let mut get_goods = match find_goods(&state.db, id).await {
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

    let updated_goods = match update_goods(&state.db, get_goods).await {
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
    let deleted_goods = match delete_goods(&state.db, id).await {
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
