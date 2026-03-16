//! File: crates/app/src/http/error.rs
//! Summary: Shared HTTP error response helpers.
//! Comment: Keep error shape consistent across endpoints.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use protocol::ErrorCode;

#[derive(Serialize)]
pub struct ErrorResponse {
    pub code: ErrorCode,
    pub message: &'static str,
}

// 错误响应的统一格式
pub fn json_error(status: StatusCode, code: ErrorCode, message: &'static str) -> Response {
    (status, Json(ErrorResponse { code, message })).into_response()
}

// 将数据库错误映射为 HTTP 错误响应
pub fn map_db_error(err: sqlx::Error) -> Response {
    if let sqlx::Error::Database(db_err) = &err {
        if let Some(code) = db_err.code() {
            // 外键约束失败，可能是频道不存在
            if code == "23503" {
                return json_error(
                    StatusCode::NOT_FOUND,
                    ErrorCode::ChannelNotFound,
                    "channel not found",
                );
            }
            // 表不存在，可能是频道表未创建
            if code == "42P01" {
                return json_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ErrorCode::UndefinedTable,
                    "undefined table",
                );
            }
            // 列不存在，可能是频道表结构不正确
            if code == "42703" {
                return json_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ErrorCode::UndefinedColumn,
                    "undefined column",
                );
            }
        }
    }

    // 其他错误统一返回 500
    json_error(
        StatusCode::INTERNAL_SERVER_ERROR,
        ErrorCode::InternalError,
        "internal server error",
    )
}
