use sqlx::postgres::PgRow;

/// Basic factories to transform request, PgRow, and entity
/// R is request struct
/// E is entity struct
pub trait TraitFactory<R, E> {
    fn request_to_entity(request: R) -> E;
    fn pg_row_to_entity(pg_row: PgRow) -> E;
    fn pg_vec_row_to_vec_entity(pg_vec_row: Vec<PgRow>) -> Vec<E>;
}
