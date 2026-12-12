use serde::Serialize;

#[derive(Debug, PartialEq, Eq)]
pub enum ApiStatus {
    Ok,
    Created,
    RequestPayloadError,
    DBError,
    DBRecordNotFound,
}

#[derive(Serialize)]
pub struct ApiResponse<'a, T> {
    pub sucess: bool,
    pub message: &'a str,
    pub metadata: T,
}
