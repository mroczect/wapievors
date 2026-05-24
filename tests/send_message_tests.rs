#![cfg(test)]

use mockito::{Matcher, Server, ServerGuard};
use serde_json::json;
use wapievors::api::send_message::*;
use wapievors::handler::{Client, Config};

async fn create_mock_client(server: &ServerGuard) -> Client {
    let config = Config::new(server.url(), "test-api-key").with_timeout(5);
    Client::new(config).unwrap()
}

fn dummy_message_key() -> serde_json::Value {
    json!({
        "remoteJid": "628123456789@s.whatsapp.net",
        "fromMe": true,
        "id": "dummy123"
    })
}

#[tokio::test]
async fn test_send_text_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let request = SendPlainTextRequest::builder()
        .number("628123456789")
        .text("Hello World")
        .delay(1)
        .link_preview(true)
        .build()
        .unwrap();

    let expected_body = json!({
        "number": "628123456789",
        "text": "Hello World",
        "delay": 1,
        "linkPreview": true
    });

    let mock_response = json!({
        "key": dummy_message_key(),
        "message": { "extendedTextMessage": { "text": "Hello World" } },
        "messageTimestamp": "1234567890",
        "status": "success"
    });

    let mock = server
        .mock("POST", "/message/sendText/my-instance")
        .match_header("apikey", "test-api-key")
        .match_header("content-type", "application/json")
        .match_body(Matcher::Json(expected_body))
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(mock_response.to_string())
        .create();

    let response = client.send_text("my-instance", &request).await.unwrap();
    assert_eq!(response.status, "success");
    mock.assert();
}

#[tokio::test]
async fn test_send_media_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let request = SendMediaRequest::builder()
        .number("628123456789")
        .mediatype("image")
        .mimetype("image/jpeg")
        .caption("Test image")
        .media("https://example.com/image.jpg")
        .file_name("image.jpg")
        .delay(1)
        .build()
        .unwrap();

    let expected_body = json!({
        "number": "628123456789",
        "mediatype": "image",
        "mimetype": "image/jpeg",
        "caption": "Test image",
        "media": "https://example.com/image.jpg",
        "fileName": "image.jpg",
        "delay": 1
    });

    let mock_response = json!({
        "key": dummy_message_key(),
        "message": { "imageMessage": { "caption": "Test image" } },
        "messageTimestamp": "1234567890",
        "status": "success"
    });

    let mock = server
        .mock("POST", "/message/sendMedia/my-instance")
        .match_body(Matcher::Json(expected_body))
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let response = client.send_media("my-instance", &request).await.unwrap();
    assert_eq!(response.status, "success");
    mock.assert();
}

#[tokio::test]
async fn test_send_buttons_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let button = ButtonItem {
        title: "reply".to_string(),
        display_text: "Click me".to_string(),
        id: "btn1".to_string(),
    };
    let request = SendButtonsRequest::builder()
        .number("628123456789")
        .title("Title")
        .description("Description")
        .footer("Footer")
        .add_button(button)
        .build()
        .unwrap();

    let expected_body = json!({
        "number": "628123456789",
        "title": "Title",
        "description": "Description",
        "footer": "Footer",
        "buttons": [{
            "title": "reply",
            "displayText": "Click me",
            "id": "btn1"
        }]
    });

    let mock_response = json!({
        "key": dummy_message_key(),
        "message": {},
        "messageTimestamp": "1234567890",
        "status": "success"
    });

    let mock = server
        .mock("POST", "/message/sendButtons/my-instance")
        .match_body(Matcher::Json(expected_body))
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let response = client.send_buttons("my-instance", &request).await.unwrap();
    assert_eq!(response.status, "success");
    mock.assert();
}

#[tokio::test]
async fn test_send_list_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let row = RowItem {
        title: "Option 1".to_string(),
        description: "Description 1".to_string(),
        row_id: "opt1".to_string(),
    };
    let section = SectionValue {
        title: "Section A".to_string(),
        rows: vec![row],
    };
    let request = SendListRequest::builder()
        .number("628123456789")
        .title("List Title")
        .description("List Description")
        .button_text("Select")
        .footer_text("Footer")
        .add_section(section)
        .build()
        .unwrap();

    let expected_body = json!({
        "number": "628123456789",
        "title": "List Title",
        "description": "List Description",
        "buttonText": "Select",
        "footerText": "Footer",
        "values": [{
            "title": "Section A",
            "rows": [{
                "title": "Option 1",
                "description": "Description 1",
                "rowId": "opt1"
            }]
        }]
    });

    let mock_response = json!({
        "key": dummy_message_key(),
        "message": {
            "messageContextInfo": { "messageSecret": "secret123" },
            "pollCreationMessage": {
                "name": "fake",
                "options": [],
                "selectableOptionsCount": 1
            }
        },
        "messageTimestamp": "1234567890",
        "status": "success"
    });

    let mock = server
        .mock("POST", "/message/sendList/my-instance")
        .match_body(Matcher::Json(expected_body))
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let response = client.send_list("my-instance", &request).await.unwrap();
    assert_eq!(response.status, "success");
    mock.assert();
}

#[tokio::test]
async fn test_send_poll_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let request = SendPollRequest::builder()
        .number("628123456789")
        .name("Poll question?")
        .selectable_count(1)
        .add_value("Yes")
        .add_value("No")
        .build()
        .unwrap();

    let expected_body = json!({
        "number": "628123456789",
        "name": "Poll question?",
        "selectableCount": 1,
        "values": ["Yes", "No"]
    });

    let mock_response = json!({
        "key": dummy_message_key(),
        "message": {
            "messageContextInfo": { "messageSecret": "secret456" },
            "pollCreationMessage": {
                "name": "Poll question?",
                "options": [{"optionName": "Yes"}, {"optionName": "No"}],
                "selectableOptionsCount": 1
            }
        },
        "messageTimestamp": "1234567890",
        "status": "success"
    });

    let mock = server
        .mock("POST", "/message/sendPoll/my-instance")
        .match_body(Matcher::Json(expected_body))
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let response = client.send_poll("my-instance", &request).await.unwrap();
    assert_eq!(response.status, "success");
    mock.assert();
}

#[tokio::test]
async fn test_send_reaction_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let request = SendReactionRequest::builder()
        .remote_jid("628123456789@s.whatsapp.net")
        .from_me(true)
        .id("MESSAGE_ID")
        .reaction("👍")
        .build()
        .unwrap();

    let expected_body = json!({
        "key": {
            "remoteJid": "628123456789@s.whatsapp.net",
            "fromMe": true,
            "id": "MESSAGE_ID"
        },
        "reaction": "👍"
    });

    let mock_response = json!({
        "key": dummy_message_key(),
        "message": {
            "reactionMessage": {
                "key": dummy_message_key(),
                "text": "👍",
                "senderTimestampMs": "1234567890"
            }
        },
        "messageTimestamp": "1234567890",
        "status": "success"
    });

    let mock = server
        .mock("POST", "/message/sendReaction/my-instance")
        .match_body(Matcher::Json(expected_body))
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let response = client.send_reaction("my-instance", &request).await.unwrap();
    assert_eq!(response.status, "success");
    mock.assert();
}

#[tokio::test]
async fn test_send_status_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let request = SendStatusRequest::builder()
        .status_type(StatusType::Text)
        .content("Hello status")
        .caption("My caption")
        .background_color("#008000")
        .font_enum(StatusFont::Serif)
        .all_contacts(false)
        .add_status_jid("628123456789@c.us")
        .build()
        .unwrap();

    let expected_body = json!({
        "type": "text",
        "content": "Hello status",
        "caption": "My caption",
        "backgroundColor": "#008000",
        "font": 1,
        "allContacts": false,
        "statusJidList": ["628123456789@c.us"]
    });

    let mock_response = json!({
        "key": { "remoteJid": "status@broadcast", "fromMe": true, "id": "STAT123" },
        "message": { "extendedTextMessage": { "text": "Hello status" } },
        "messageTimestamp": "1234567890",
        "status": "success",
        "participant": "628123456789@c.us"
    });

    let mock = server
        .mock("POST", "/message/sendStatus/my-instance")
        .match_body(Matcher::Json(expected_body))
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let response = client.send_status("my-instance", &request).await.unwrap();
    assert_eq!(response.status, "success");
    mock.assert();
}

#[tokio::test]
async fn test_send_location_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let request = SendLocationRequest::builder()
        .number("628123456789")
        .name("Office")
        .address("Jl. Contoh No. 123")
        .latitude(-6.200000)
        .longitude(106.816666)
        .build()
        .unwrap();

    let expected_body = json!({
        "number": "628123456789",
        "name": "Office",
        "address": "Jl. Contoh No. 123",
        "latitude": -6.2,
        "longitude": 106.816666
    });

    let mock_response = json!({
        "key": dummy_message_key(),
        "message": {
            "locationMessage": {
                "degreesLatitude": -6.2,
                "degreesLongitude": 106.816666,
                "name": "Office",
                "address": "Jl. Contoh No. 123",
                "contextInfo": {}
            }
        },
        "messageTimestamp": "1234567890",
        "status": "success"
    });

    let mock = server
        .mock("POST", "/message/sendLocation/my-instance")
        .match_body(Matcher::Json(expected_body))
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let response = client.send_location("my-instance", &request).await.unwrap();
    assert_eq!(response.status, "success");
    mock.assert();
}

#[tokio::test]
async fn test_send_contact_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let contact = ContactItem {
        full_name: "John Doe".to_string(),
        wuid: "628123456789".to_string(),
        phone_number: "+628123456789".to_string(),
        organization: "Acme Inc".to_string(),
        email: "john@example.com".to_string(),
        url: "https://example.com".to_string(),
    };
    let request = SendContactRequest::builder()
        .number("628123456789")
        .add_contact(contact)
        .build()
        .unwrap();

    let expected_body = json!({
        "number": "628123456789",
        "contact": [{
            "fullName": "John Doe",
            "wuid": "628123456789",
            "phoneNumber": "+628123456789",
            "organization": "Acme Inc",
            "email": "john@example.com",
            "url": "https://example.com"
        }]
    });

    let mock_response = json!({
        "key": dummy_message_key(),
        "message": {
            "contactMessage": {
                "displayName": "John Doe",
                "vcard": "BEGIN:VCARD\nVERSION:3.0\nFN:John Doe\nTEL:+628123456789\nEND:VCARD",
                "contextInfo": {}
            }
        },
        "messageTimestamp": "1234567890",
        "status": "success"
    });

    let mock = server
        .mock("POST", "/message/sendContact/my-instance")
        .match_body(Matcher::Json(expected_body))
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let response = client.send_contact("my-instance", &request).await.unwrap();
    assert_eq!(response.status, "success");
    mock.assert();
}

#[tokio::test]
async fn test_send_sticker_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let request = SendStickerRequest::builder()
        .number("628123456789")
        .sticker("https://example.com/sticker.webp")
        .build()
        .unwrap();

    let expected_body = json!({
        "number": "628123456789",
        "sticker": "https://example.com/sticker.webp"
    });

    let mock_response = json!({});

    let mock = server
        .mock("POST", "/message/sendSticker/my-instance")
        .match_body(Matcher::Json(expected_body))
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let _response = client.send_sticker("my-instance", &request).await.unwrap();
    mock.assert();
}

#[tokio::test]
async fn test_send_whatsapp_audio_success() {
    let mut server = Server::new_async().await;
    let client = create_mock_client(&server).await;

    let request = SendWhatsAppAudioRequest::builder()
        .number("628123456789")
        .audio("https://example.com/audio.ogg")
        .build()
        .unwrap();

    let expected_body = json!({
        "number": "628123456789",
        "audio": "https://example.com/audio.ogg"
    });

    let mock_response = json!({
        "key": dummy_message_key(),
        "message": {
            "audioMessage": {
                "url": "https://example.com/audio.ogg",
                "mimetype": "audio/ogg",
                "fileSha256": "abc123",
                "fileLength": "1024",
                "seconds": 30,
                "ptt": true,
                "mediaKey": "key123",
                "fileEncSha256": "def456",
                "directPath": "/path",
                "mediaKeyTimestamp": "1234567890"
            }
        },
        "messageTimestamp": "1234567890",
        "status": "success"
    });

    let mock = server
        .mock("POST", "/message/sendWhatsAppAudio/my-instance")
        .match_body(Matcher::Json(expected_body))
        .with_status(200)
        .with_body(mock_response.to_string())
        .create();

    let response = client
        .send_whatsapp_audio("my-instance", &request)
        .await
        .unwrap();
    assert_eq!(response.status, "success");
    mock.assert();
}
