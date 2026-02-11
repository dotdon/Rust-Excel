use axum::body::Body;
use axum::http::{self, Request, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;

fn app() -> axum::Router {
    rust_excel_api::app()
}

#[tokio::test]
async fn create_workbook_and_get_info() {
    let app = app();

    // Create a new workbook
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/workbooks")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::CREATED);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let id = json["id"].as_str().unwrap();
    assert!(!id.is_empty());

    // Get workbook info
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/workbooks/{id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["sheet_count"], 1);
    assert_eq!(json["sheets"][0]["name"], "Sheet1");
}

#[tokio::test]
async fn write_and_read_cell() {
    let app = app();

    // Create workbook
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/workbooks")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let id = json["id"].as_str().unwrap().to_string();

    // Write a number to cell (1, 1)
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/workbooks/{id}/sheets/Sheet1/cells/1/1"))
                .header(http::header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"value": {"type": "Number", "value": 99.5}}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Read it back
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/workbooks/{id}/sheets/Sheet1/cells/1/1"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["value"]["type"], "Number");
    assert_eq!(json["value"]["value"], 99.5);
}

#[tokio::test]
async fn sheet_crud() {
    let app = app();

    // Create workbook
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/workbooks")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let id = json["id"].as_str().unwrap().to_string();

    // Add a sheet
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/workbooks/{id}/sheets"))
                .header(http::header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"name": "Sales"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);

    // List sheets
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/workbooks/{id}/sheets"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let sheets = json["sheets"].as_array().unwrap();
    assert_eq!(sheets.len(), 2);

    // Rename sheet
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PATCH")
                .uri(format!("/workbooks/{id}/sheets/Sales"))
                .header(http::header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"new_name": "Revenue"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // Delete the renamed sheet
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/workbooks/{id}/sheets/Revenue"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);

    // Verify only Sheet1 remains
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/workbooks/{id}/sheets"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let sheets = json["sheets"].as_array().unwrap();
    assert_eq!(sheets.len(), 1);
    assert_eq!(sheets[0], "Sheet1");
}

#[tokio::test]
async fn not_found_for_missing_workbook() {
    let app = app();

    let resp = app
        .oneshot(
            Request::builder()
                .uri("/workbooks/nonexistent-id")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn download_round_trip() {
    let app = app();

    // Create workbook and write a cell
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/workbooks")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let id = json["id"].as_str().unwrap().to_string();

    // Write a string cell
    app.clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/workbooks/{id}/sheets/Sheet1/cells/1/1"))
                .header(http::header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"value": {"type": "String", "value": "round-trip"}}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    // Download the .xlsx bytes
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/workbooks/{id}/download"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let xlsx_bytes = resp.into_body().collect().await.unwrap().to_bytes();
    assert!(!xlsx_bytes.is_empty());

    // Re-upload and verify the cell value persisted
    let boundary = "----testboundary";
    let multipart_body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"test.xlsx\"\r\nContent-Type: application/octet-stream\r\n\r\n"
    );
    let mut body_bytes = multipart_body.into_bytes();
    body_bytes.extend_from_slice(&xlsx_bytes);
    body_bytes.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/workbooks/upload")
                .header(
                    http::header::CONTENT_TYPE,
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body_bytes))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let id2 = json["id"].as_str().unwrap().to_string();

    // Read cell from re-uploaded workbook
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/workbooks/{id2}/sheets/Sheet1/cells/1/1"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["value"]["type"], "String");
    assert_eq!(json["value"]["value"], "round-trip");
}

#[tokio::test]
async fn delete_workbook() {
    let app = app();

    // Create
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/workbooks")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = resp.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let id = json["id"].as_str().unwrap().to_string();

    // Delete
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/workbooks/{id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);

    // Verify gone
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/workbooks/{id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}
