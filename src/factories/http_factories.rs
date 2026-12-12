use axum::{Json, http::StatusCode};

use crate::models::http_models::{ApiResponse, ApiStatus};

pub fn http_response<T>(
    status: ApiStatus,
    message: &str,
    metadata: T,
) -> (StatusCode, Json<ApiResponse<'_, T>>) {
    let status_code = match status {
        ApiStatus::Ok => StatusCode::OK,
        ApiStatus::Created => StatusCode::CREATED,
        ApiStatus::RequestPayloadError => StatusCode::BAD_REQUEST,
        ApiStatus::DBError => StatusCode::INTERNAL_SERVER_ERROR,
        ApiStatus::DBRecordNotFound => StatusCode::NOT_FOUND,
    };
    let sucess = match status {
        ApiStatus::Ok => true,
        ApiStatus::Created => true,
        ApiStatus::RequestPayloadError => false,
        ApiStatus::DBError => false,
        ApiStatus::DBRecordNotFound => false,
    };

    (
        status_code,
        Json(ApiResponse {
            sucess,
            message,
            metadata,
        }),
    )
}
