use std::{io, net::SocketAddr, path::PathBuf};

use axum::{
    Json, Router, extract::State, http::HeaderValue, middleware, response::Response, routing::get,
};

use crate::health::{self, Health};

fn router(vault: Option<PathBuf>) -> Router {
    Router::new()
        .route("/v1/health", get(get_health))
        .layer(middleware::map_response(
            |mut response: Response| async move {
                response
                    .headers_mut()
                    .insert("x-api-version", HeaderValue::from_static("v1"));
                response
            },
        ))
        .with_state(vault)
}

async fn get_health(State(vault): State<Option<PathBuf>>) -> Json<Health> {
    let status = match vault {
        Some(path) => tokio::task::spawn_blocking(move || health::probe(Some(&path)))
            .await
            .unwrap_or(health::VaultStatus::Unavailable),
        None => health::probe(None),
    };
    Json(Health {
        status: "ok",
        vault: status,
    })
}

pub(crate) async fn serve(bind: SocketAddr, vault: Option<PathBuf>) -> io::Result<()> {
    let listener = tokio::net::TcpListener::bind(bind).await?;
    eprintln!("MALT listening on http://{}", listener.local_addr()?);
    axum::serve(listener, router(vault)).await
}

#[cfg(test)]
mod tests {
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use super::*;

    #[tokio::test]
    async fn health_reports_liveness_separately_from_the_vault() {
        for (vault, state) in [
            (None, "unconfigured"),
            (Some(PathBuf::from(".")), "readable"),
            (Some(PathBuf::from(file!())), "unavailable"),
        ] {
            let response = router(vault)
                .oneshot(Request::get("/v1/health").body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(response.headers()["x-api-version"], "v1");
            let body = to_bytes(response.into_body(), 2048).await.unwrap();
            assert_eq!(
                serde_json::from_slice::<Value>(&body).unwrap(),
                json!({"status": "ok", "vault": state}),
            );
        }
    }
}
