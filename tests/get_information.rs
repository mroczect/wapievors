use wapievors::api::InformationResponse;
use wapievors::handler::{Client, Config, WapiError};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_get_information_success() {
    let mock_server = MockServer::start().await;

    let expected_response = InformationResponse {
        status: 200,
        message: "OK".to_string(),
        version: "1.0.0".to_string(),
        swagger: "/swagger".to_string(),
        manager: "manager".to_string(),
        documentation: "/docs".to_string(),
    };

    Mock::given(method("GET"))
        .and(path("/"))
        .and(header("apikey", "test-api-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&expected_response))
        .mount(&mock_server)
        .await;

    let config = Config::new(mock_server.uri(), "test-api-key");
    let client = Client::new(config).unwrap();

    let result = client.get_information().await.unwrap();

    assert_eq!(result.status, expected_response.status);
    assert_eq!(result.message, expected_response.message);
    assert_eq!(result.version, expected_response.version);
    assert_eq!(result.swagger, expected_response.swagger);
    assert_eq!(result.manager, expected_response.manager);
    assert_eq!(result.documentation, expected_response.documentation);
}

#[tokio::test]
async fn test_get_information_unauthorized() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/"))
        .respond_with(ResponseTemplate::new(401).set_body_json(serde_json::json!({
            "error": "Invalid API key"
        })))
        .mount(&mock_server)
        .await;

    let config = Config::new(mock_server.uri(), "wrong-key");
    let client = Client::new(config).unwrap();

    let err = client.get_information().await.unwrap_err();
    assert!(matches!(err, WapiError::Unauthorized(_)));
}

#[tokio::test]
async fn test_get_information_not_found() {
    let mock_server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/"))
        .respond_with(ResponseTemplate::new(404).set_body_json(serde_json::json!({
            "error": "Endpoint not found"
        })))
        .mount(&mock_server)
        .await;

    let config = Config::new(mock_server.uri(), "test");
    let client = Client::new(config).unwrap();

    let err = client.get_information().await.unwrap_err();
    assert!(matches!(err, WapiError::NotFound(_)));
}
