#![cfg(test)]

use mockito::{Matcher, Server, ServerGuard};
use serde_json::json;
use wapievors::api::settings::*;
use wapievors::handler::{Client, Config};

async fn create_mock_client(server: &ServerGuard) -> Client {
    let config = Config::new(server.url(), "test-api-key").with_timeout(5);
    Client::new(config).unwrap()
}

#[tokio::test]
async fn test_find_settings_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock_response = json!({
        "reject_call": true,
        "groups_ignore": false,
        "always_online": true,
        "read_messages": true,
        "read_status": false,
        "sync_full_history": true
    });

    let mock = server
        .mock("GET", "/settings/find/my-instance")
        .match_header("apikey", "test-api-key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(mock_response.to_string())
        .create();

    let request = FindSettingsRequest::new("my-instance");
    let response = client.find_settings(&request).await.unwrap();

    assert!(response.reject_call);
    assert!(!response.groups_ignore);
    assert!(response.always_online);
    assert!(response.read_messages);
    assert!(!response.read_status);
    assert!(response.sync_full_history);

    mock.assert();
}

#[tokio::test]
async fn test_find_settings_validation_fails() {
    let req = FindSettingsRequest::new("");
    let err = req.validate().unwrap_err();
    assert!(matches!(
        err,
        wapievors::handler::WapiError::InvalidParameter(_)
    ));

    let req = FindSettingsRequest::new("invalid name with space");
    let err = req.validate().unwrap_err();
    assert!(matches!(
        err,
        wapievors::handler::WapiError::InvalidParameter(_)
    ));
}

#[tokio::test]
async fn test_find_settings_api_error() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("GET", "/settings/find/error-instance")
        .with_status(404)
        .with_body(json!({"error": "Instance not found"}).to_string())
        .create();

    let req = FindSettingsRequest::new("error-instance");
    let err = client.find_settings(&req).await.unwrap_err();
    assert!(matches!(err, wapievors::handler::WapiError::NotFound(_)));
    mock.assert();
}

#[tokio::test]
async fn test_find_settings_unauthorized() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("GET", "/settings/find/secret")
        .with_status(401)
        .with_body(json!({"error": "Invalid API key"}).to_string())
        .create();

    let req = FindSettingsRequest::new("secret");
    let err = client.find_settings(&req).await.unwrap_err();
    assert!(matches!(
        err,
        wapievors::handler::WapiError::Unauthorized(_)
    ));
    mock.assert();
}

#[tokio::test]
async fn test_find_settings_rate_limited() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("GET", "/settings/find/ratelimit")
        .with_status(429)
        .create();

    let req = FindSettingsRequest::new("ratelimit");
    let err = client.find_settings(&req).await.unwrap_err();
    assert!(matches!(err, wapievors::handler::WapiError::RateLimited));
    mock.assert();
}

#[tokio::test]
async fn test_set_settings_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock_response = json!({
        "settings": {
            "instanceName": "my-instance",
            "settings": {
                "reject_call": true,
                "groups_ignore": false,
                "always_online": true,
                "read_messages": true,
                "read_status": false,
                "sync_full_history": true
            }
        }
    });

    let expected_body = json!({
        "rejectCall": true,
        "msgCall": "Call rejected",
        "groupsIgnore": false,
        "alwaysOnline": true,
        "readMessages": true,
        "readStatus": false,
        "syncFullHistory": true
    });

    // ---- ROBUST FIX: gunakan Matcher::Json, bukan string literal ----
    let mock = server
        .mock("POST", "/settings/set/my-instance")
        .match_header("apikey", "test-api-key")
        .match_header("content-type", "application/json")
        .match_body(Matcher::Json(expected_body.clone())) // <-- kunci perbaikan
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(mock_response.to_string())
        .create();

    let request = SetSettingsRequest::builder()
        .reject_call(true)
        .msg_call("Call rejected")
        .groups_ignore(false)
        .always_online(true)
        .read_messages(true)
        .read_status(false)
        .sync_full_history(true)
        .build();

    let response = client.set_settings("my-instance", &request).await.unwrap();

    assert_eq!(response.settings.instance_name, "my-instance");
    assert!(response.settings.settings.reject_call);
    assert!(!response.settings.settings.groups_ignore);
    assert!(response.settings.settings.always_online);
    assert!(response.settings.settings.read_messages);
    assert!(!response.settings.settings.read_status);
    assert!(response.settings.settings.sync_full_history);

    mock.assert();
}

#[tokio::test]
async fn test_set_settings_validation_invalid_instance() {
    let request = SetSettingsRequest::builder()
        .reject_call(false)
        .msg_call("")
        .groups_ignore(false)
        .always_online(false)
        .read_messages(false)
        .read_status(false)
        .sync_full_history(false)
        .build();

    // Tidak perlu client nyata, cukup panggil fungsi dengan client dummy tapi skip validasi instans?
    // Lebih baik buat client dummy yang tidak akan dipakai karena error duluan.
    // Gunakan Config dummy dengan base_url tidak penting.
    let dummy_config = Config::new("http://dummy", "dummy");
    let dummy_client = Client::new(dummy_config).unwrap();

    let err = set_settings(&dummy_client, "", &request).await.unwrap_err();
    assert!(matches!(
        err,
        wapievors::handler::WapiError::InvalidParameter(_)
    ));

    let err = set_settings(&dummy_client, "invalid name", &request)
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        wapievors::handler::WapiError::InvalidParameter(_)
    ));
}

#[tokio::test]
async fn test_set_settings_api_error() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("POST", "/settings/set/fail-instance")
        .with_status(400)
        .with_body(json!({"error": "Invalid settings"}).to_string())
        .create();

    let request = SetSettingsRequest::builder()
        .reject_call(false)
        .msg_call("")
        .groups_ignore(false)
        .always_online(false)
        .read_messages(false)
        .read_status(false)
        .sync_full_history(false)
        .build();

    let err = client
        .set_settings("fail-instance", &request)
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        wapievors::handler::WapiError::Api { status: 400, .. }
    ));
    mock.assert();
}

#[test]
fn test_find_settings_request_builder() {
    let req = FindSettingsRequest::builder("test-instance").build();
    assert_eq!(req.instance, "test-instance");
}

#[test]
fn test_set_settings_request_builder() {
    let req = SetSettingsRequest::builder()
        .reject_call(true)
        .msg_call("Custom message")
        .groups_ignore(true)
        .always_online(false)
        .read_messages(false)
        .read_status(true)
        .sync_full_history(true)
        .build();

    assert!(req.reject_call);
    assert_eq!(req.msg_call, "Custom message");
    assert!(req.groups_ignore);
    assert!(!req.always_online);
    assert!(!req.read_messages);
    assert!(req.read_status);
    assert!(req.sync_full_history);
}
