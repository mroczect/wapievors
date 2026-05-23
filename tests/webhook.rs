#![cfg(test)]

use mockito::{Server, ServerGuard};
use serde_json::json;
use wapievors::api::webhook::{
    FindWebhookRequest, SetWebhookRequest, WebhookEvent, find_webhook, set_webhook,
};
use wapievors::handler::{Client, Config, WapiError};

async fn create_mock_client(server: &ServerGuard) -> Client {
    let config = Config::new(server.url(), "test-api-key").with_timeout(5);
    Client::new(config).unwrap()
}

#[tokio::test]
async fn test_find_webhook_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock_response = json!({
        "enabled": true,
        "url": "https://webhook.example.com",
        "events": ["MESSAGES_UPSERT", "QRCODE_UPDATED"]
    });

    let mock = server
        .mock("GET", "/webhook/find/my-instance")
        .match_header("apikey", "test-api-key")
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let request = FindWebhookRequest::new("my-instance");
    let response = find_webhook(&client, &request).await.unwrap();

    assert!(response.enabled);
    assert_eq!(response.url, "https://webhook.example.com");
    assert_eq!(response.events.len(), 2);
    mock.assert();
}

#[tokio::test]
async fn test_find_webhook_not_found() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("GET", "/webhook/find/missing")
        .with_status(404)
        .with_body(json!({"error": "Webhook not found"}).to_string())
        .create();

    let request = FindWebhookRequest::new("missing");
    let err = find_webhook(&client, &request).await.unwrap_err();
    assert!(matches!(err, WapiError::NotFound(_)));
    mock.assert();
}

#[tokio::test]
async fn test_find_webhook_unauthorized() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("GET", "/webhook/find/inst")
        .with_status(401)
        .with_body(json!({"error": "Invalid API key"}).to_string())
        .create();

    let request = FindWebhookRequest::new("inst");
    let err = find_webhook(&client, &request).await.unwrap_err();
    assert!(matches!(err, WapiError::Unauthorized(_)));
    mock.assert();
}

#[tokio::test]
async fn test_find_webhook_validation_invalid_instance() {
    let config = Config::new("http://fake", "key").with_timeout(1);
    let client = Client::new(config).unwrap();

    let request = FindWebhookRequest::new("");
    let err = find_webhook(&client, &request).await.unwrap_err();
    assert!(matches!(err, WapiError::InvalidParameter(_)));

    let request = FindWebhookRequest::new("invalid name with space");
    let err = find_webhook(&client, &request).await.unwrap_err();
    assert!(matches!(err, WapiError::InvalidParameter(_)));
}

#[tokio::test]
async fn test_set_webhook_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock_response = json!({
        "webhook": {
            "instanceName": "my-instance",
            "webhook": {
                "url": "https://new-webhook.com",
                "events": ["MESSAGES_UPSERT"],
                "enabled": true
            }
        }
    });

    let mock = server
        .mock("POST", "/webhook/set/my-instance")
        .match_header("content-type", "application/json")
        .match_body(mockito::Matcher::Any)
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let request = SetWebhookRequest::builder()
        .enabled(true)
        .url("https://new-webhook.com")
        .webhook_by_events(true)
        .webhook_base64(false)
        .events(vec![WebhookEvent::MessagesUpsert])
        .build();

    let response = set_webhook(&client, "my-instance", &request).await.unwrap();

    assert_eq!(response.webhook.instance_name, "my-instance");
    assert_eq!(response.webhook.webhook.url, "https://new-webhook.com");
    assert!(response.webhook.webhook.enabled);
    mock.assert();
}

#[tokio::test]
async fn test_set_webhook_validation_fails() {
    let config = Config::new("http://fake", "key").with_timeout(1);
    let client = Client::new(config).unwrap();

    let request = SetWebhookRequest::builder()
        .enabled(true)
        .url("https://valid.com")
        .webhook_by_events(true)
        .webhook_base64(false)
        .events(vec![WebhookEvent::MessagesUpsert])
        .build();

    let err = set_webhook(&client, "", &request).await.unwrap_err();
    assert!(matches!(err, WapiError::InvalidParameter(_)));

    let err = set_webhook(&client, "bad name", &request)
        .await
        .unwrap_err();
    assert!(matches!(err, WapiError::InvalidParameter(_)));

    let invalid_req = SetWebhookRequest::builder()
        .enabled(true)
        .url("")
        .webhook_by_events(true)
        .webhook_base64(false)
        .events(vec![WebhookEvent::MessagesUpsert])
        .build();
    let err = set_webhook(&client, "inst", &invalid_req)
        .await
        .unwrap_err();
    assert!(matches!(err, WapiError::InvalidParameter(_)));

    let invalid_req = SetWebhookRequest::builder()
        .enabled(true)
        .url("ftp://invalid")
        .webhook_by_events(true)
        .webhook_base64(false)
        .events(vec![WebhookEvent::MessagesUpsert])
        .build();
    let err = set_webhook(&client, "inst", &invalid_req)
        .await
        .unwrap_err();
    assert!(matches!(err, WapiError::InvalidParameter(_)));

    let invalid_req = SetWebhookRequest::builder()
        .enabled(true)
        .url("https://valid.com")
        .webhook_by_events(true)
        .webhook_base64(false)
        .events(vec![])
        .build();
    let err = set_webhook(&client, "inst", &invalid_req)
        .await
        .unwrap_err();
    assert!(matches!(err, WapiError::InvalidParameter(_)));
}

#[tokio::test]
async fn test_set_webhook_api_error() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("POST", "/webhook/set/fail-instance")
        .with_status(400)
        .with_body(json!({"error": "Invalid webhook configuration"}).to_string())
        .create();

    let request = SetWebhookRequest::builder()
        .enabled(true)
        .url("https://example.com")
        .webhook_by_events(true)
        .webhook_base64(false)
        .events(vec![WebhookEvent::MessagesUpsert])
        .build();

    let err = set_webhook(&client, "fail-instance", &request)
        .await
        .unwrap_err();
    assert!(matches!(err, WapiError::Api { status: 400, .. }));
    mock.assert();
}

#[tokio::test]
async fn test_set_webhook_rate_limited() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("POST", "/webhook/set/throttled")
        .with_status(429)
        .with_body("Too many requests")
        .create();

    let request = SetWebhookRequest::builder()
        .enabled(true)
        .url("https://example.com")
        .webhook_by_events(true)
        .webhook_base64(false)
        .events(vec![WebhookEvent::MessagesUpsert])
        .build();

    let err = set_webhook(&client, "throttled", &request)
        .await
        .unwrap_err();
    assert!(matches!(err, WapiError::RateLimited));
    mock.assert();
}
