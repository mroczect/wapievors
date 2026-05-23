#![cfg(test)]

use mockito::{Matcher, Server, ServerGuard};
use serde_json::json;
use std::sync::Once;
use wapievors::api::instances::*;
use wapievors::handler::{Client, Config, WapiError};

static INIT: Once = Once::new();

fn init_tracing() {
    INIT.call_once(|| {
        let _ = tracing_subscriber::fmt()
            .with_env_filter("debug")
            .try_init();
    });
}

async fn create_mock_client(server: &ServerGuard) -> Client {
    let config = Config::new(server.url(), "test-api-key").with_timeout(5);
    Client::new(config).unwrap()
}

#[tokio::test]
async fn test_create_instance_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock_response = json!({
        "instance": {
            "instanceName": "my-instance",
            "instanceId": "inst_123",
            "webhookWaBusiness": null,
            "accessTokenWaBusiness": "token123",
            "status": "created"
        },
        "hash": {
            "apikey": "apikey123"
        },
        "settings": {
            "rejectCall": false,
            "msgCall": "",
            "groupsIgnore": false,
            "alwaysOnline": false,
            "readMessages": true,
            "readStatus": true,
            "syncFullHistory": false
        }
    });

    let mock = server
        .mock("POST", "/instance/create")
        .match_header("apikey", "test-api-key")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(mock_response.to_string())
        .create();

    let request = CreateInstanceRequest::builder("my-instance", Integration::WhatsAppBaileys)
        .with_read_messages(true)
        .build();

    let response = client.create_instance(&request).await.unwrap();

    assert_eq!(response.instance.instance_name, "my-instance");
    assert_eq!(response.instance.status, "created");
    assert_eq!(response.hash.apikey, "apikey123");
    assert!(response.settings.read_messages);

    mock.assert();
}

#[tokio::test]
async fn test_create_instance_validation_fails() {
    let request = CreateInstanceRequest::builder("", Integration::WhatsAppBaileys).build();
    let err = request.validate().unwrap_err();
    assert!(matches!(err, WapiError::InvalidParameter(_)));
}

#[tokio::test]
async fn test_create_instance_api_error() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("POST", "/instance/create")
        .with_status(400)
        .with_body(json!({"error": "Instance already exists"}).to_string())
        .create();

    let request = CreateInstanceRequest::builder("duplicate", Integration::WhatsAppBaileys).build();
    let err = client.create_instance(&request).await.unwrap_err();
    assert!(matches!(err, WapiError::Api { status: 400, .. }));
    mock.assert();
}

#[tokio::test]
async fn test_delete_instance_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock_response = json!({
        "status": "success",
        "error": false,
        "response": {
            "message": "Instance deleted successfully"
        }
    });

    let mock = server
        .mock("DELETE", "/instance/delete/test-instance")
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let request = DeleteInstanceRequest::new("test-instance");
    let response = client.delete_instance(&request).await.unwrap();

    assert_eq!(response.status, "success");
    assert!(!response.error);
    assert_eq!(response.response.message, "Instance deleted successfully");
    mock.assert();
}

#[tokio::test]
async fn test_delete_instance_validation_invalid_name() {
    let req = DeleteInstanceRequest::new("");
    let err = req.validate().unwrap_err();
    assert!(matches!(err, WapiError::InvalidParameter(_)));

    let req = DeleteInstanceRequest::new("invalid name with space");
    let err = req.validate().unwrap_err();
    assert!(matches!(err, WapiError::InvalidParameter(_)));
}

#[tokio::test]
async fn test_logout_instance_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock_response = json!({
        "success": true,
        "message": "Logged out"
    });

    let mock = server
        .mock("DELETE", "/instance/logout/my-instance")
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let request = LogoutInstanceRequest::new("my-instance");
    let response = client.logout_instance(&request).await.unwrap();

    match response {
        LogoutResponse::Simple { success, message } => {
            assert!(success);
            assert_eq!(message, Some("Logged out".into()));
        }
        _ => panic!("Expected Simple variant"),
    }
    mock.assert();
}

#[tokio::test]
async fn test_fetch_instances_all() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock_response = json!([
        {
            "instance": {
                "instanceName": "inst1",
                "instanceId": "id1",
                "status": "connected",
                "integration": {
                    "integration": "WHATSAPP-BAILEYS"
                }
            }
        },
        {
            "instance": {
                "instanceName": "inst2",
                "instanceId": "id2",
                "status": "disconnected",
                "integration": {}
            }
        }
    ]);

    let mock = server
        .mock("GET", "/instance/fetchInstances")
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let response = client.fetch_instances(None).await.unwrap();
    assert_eq!(response.len(), 2);
    assert_eq!(response[0].instance.instance_name, "inst1");
    mock.assert();
}

#[tokio::test]
async fn test_fetch_instances_with_query() {
    init_tracing();
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("GET", "/instance/fetchInstances")
        .match_query(Matcher::UrlEncoded(
            "instanceName".into(),
            "my-instance".into(),
        ))
        .with_status(200)
        .with_body("[]")
        .create();

    let request = FetchInstancesRequest::builder()
        .with_instance_name("my-instance")
        .build();
    let _ = client.fetch_instances(Some(&request)).await.unwrap();
    mock.assert();
}

#[tokio::test]
async fn test_instance_connect_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock_response = json!({
        "pairingCode": "ABC123",
        "code": "123456",
        "count": 2
    });

    let mock = server
        .mock("GET", "/instance/connect/my-instance")
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let request = InstanceConnectRequest::new("my-instance");
    let response = client.instance_connect(&request).await.unwrap();

    assert_eq!(response.pairing_code, "ABC123");
    assert_eq!(response.code, "123456");
    assert_eq!(response.count, 2);
    mock.assert();
}

#[tokio::test]
async fn test_instance_connect_with_number() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("GET", "/instance/connect/my-instance")
        .match_query(Matcher::UrlEncoded("number".into(), "123456789".into()))
        .with_status(200)
        .with_body(json!({"pairingCode":"XYZ","code":"000","count":1}).to_string())
        .create();

    let request = InstanceConnectRequest::builder("my-instance")
        .with_number("123456789")
        .build();
    let _ = client.instance_connect(&request).await.unwrap();
    mock.assert();
}

#[tokio::test]
async fn test_instance_connect_validation_invalid_number() {
    let request = InstanceConnectRequest::builder("inst")
        .with_number("+12a")
        .build();
    let err = request.validate().unwrap_err();
    assert!(matches!(err, WapiError::InvalidParameter(_)));
}

#[tokio::test]
async fn test_restart_instance_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock_response = json!({
        "instance": {
            "instanceName": "my-instance",
            "state": "restarting"
        }
    });

    let mock = server
        .mock("PUT", "/instance/restart/my-instance")
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let request = RestartInstanceRequest::new("my-instance");
    let response = client.restart_instance(&request).await.unwrap();

    assert_eq!(response.instance.instance_name, "my-instance");
    assert_eq!(response.instance.state, "restarting");
    mock.assert();
}

#[tokio::test]
async fn test_set_presence_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock_response = json!({});

    let mock = server
        .mock("POST", "/instance/setPresence/my-instance")
        .match_header("content-type", "application/json")
        .match_body(serde_json::to_vec(&json!({"presence":"available"})).unwrap())
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let request = SetPresenceRequest::new(Presence::Available);
    let response = client.set_presence("my-instance", &request).await.unwrap();

    assert_eq!(response, SetPresenceResponse {});
    mock.assert();
}

#[tokio::test]
async fn test_set_presence_validation_invalid_instance() {
    let config = Config::new("http://fake", "key").with_timeout(1);
    let client = Client::new(config).unwrap();
    let request = SetPresenceRequest::new(Presence::Available);
    let err = client.set_presence("", &request).await.unwrap_err();
    assert!(matches!(err, WapiError::InvalidParameter(_)));
}

#[test]
fn test_create_instance_builder() {
    let req = CreateInstanceRequest::builder("test", Integration::WhatsAppBaileys)
        .with_token("mytoken")
        .with_qrcode(true)
        .with_number("5511999999999")
        .with_reject_call(true)
        .with_msg_call("Call rejected")
        .with_groups_ignore(true)
        .with_always_online(true)
        .with_read_messages(false)
        .with_read_status(false)
        .with_sync_full_history(true)
        .with_proxy_host("proxy.example.com")
        .with_proxy_port("8080")
        .build();

    assert_eq!(req.instance_name, "test");
    assert_eq!(req.token, Some("mytoken".into()));
    assert_eq!(req.qrcode, Some(true));
    assert_eq!(req.reject_call, Some(true));
}

#[test]
fn test_logout_instance_builder() {
    let req = LogoutInstanceRequest::builder("my-instance").build();
    assert_eq!(req.instance, "my-instance");
}

#[test]
fn test_restart_instance_builder() {
    let req = RestartInstanceRequest::builder("restart-me").build();
    assert_eq!(req.instance, "restart-me");
}

#[test]
fn test_fetch_instances_builder() {
    let req = FetchInstancesRequest::builder()
        .with_instance_name("foo")
        .with_instance_id("bar")
        .build();
    assert_eq!(req.instance_name, Some("foo".into()));
    assert_eq!(req.instance_id, Some("bar".into()));
}

#[test]
fn test_instance_connect_builder() {
    let req = InstanceConnectRequest::builder("connect-inst")
        .with_number("+123456")
        .build();
    assert_eq!(req.instance, "connect-inst");
    assert_eq!(req.number, Some("+123456".into()));
}

#[tokio::test]
async fn test_api_returns_401_unauthorized() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("GET", "/instance/fetchInstances")
        .with_status(401)
        .with_body(json!({"error": "Invalid API key"}).to_string())
        .create();

    let err = client.fetch_instances(None).await.unwrap_err();
    assert!(matches!(err, WapiError::Unauthorized(_)));
    mock.assert();
}

#[tokio::test]
async fn test_api_returns_429_rate_limited() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let mock = server
        .mock("DELETE", "/instance/delete/test")
        .with_status(429)
        .with_body("Too many requests")
        .create();

    let req = DeleteInstanceRequest::new("test");
    let err = client.delete_instance(&req).await.unwrap_err();
    assert!(matches!(err, WapiError::RateLimited));
    mock.assert();
}
