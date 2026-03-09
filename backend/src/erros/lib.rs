use actix_web::{error, http::StatusCode, HttpResponse, Responder};
use serde::Serialize;
use thiserror::Error; // Para no escribir tanto código repetitivo

#[derive(Debug, Serialize)]
struct ErrorResponse {
    message: String,
}

#[derive(Error, Debug)]
pub enum MyApiError {
    #[error("Recurso no encontrado")]
    NotFound,
    #[error("Error interno del servidor")]
    InternalError,
    #[error("Bad Request: {0}")]
    ValidationError(String),
    #[error("Error de base de datos")]
    DatabaseError(#[from] sqlx::Error),
}

// Implementamos ResponseError (Punto 1 y 2 de tu resumen)
impl error::ResponseError for MyApiError {
    fn status_code(&self) -> StatusCode {
        match *self {
            MyApiError::NotFound => StatusCode::NOT_FOUND,
            MyApiError::InternalError => StatusCode::INTERNAL_SERVER_ERROR,
            MyApiError::ValidationError(_) => StatusCode::BAD_REQUEST,
        }
    }

    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(self.status_code())
            .json(ErrorResponse { message: self.to_string() })
    }
}
