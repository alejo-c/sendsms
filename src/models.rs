use reqwest::{Error, StatusCode, blocking::Client};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct SMSResponse {
    account_sid: Option<String>,
    api_version: String,
    body: String,
    date_created: String,
    date_sent: String,
    date_updated: String,
    direction: String,
    error_code: String,
    error_message: String,
    from: String,
    messaging_service_sid: String,
    num_media: String,
    num_segments: String,
    price: String,
    price_unit: String,
    sid: String,
    status: String,
    subresource_uris: SubresourceUris,
    to: String,
    uri: String,
}

#[derive(Serialize, Deserialize)]
pub struct SubresourceUris {
    all_time: String,
    today: String,
    yesterday: String,
    this_month: String,
    last_month: String,
    daily: String,
    monthly: String,
    yearly: String,
}

#[derive(Serialize, Deserialize)]
pub struct ErrorResponse {
    code: u16,
    message: String,
    more_info: String,
    status: u16,
}

pub fn handle_error(body: String) {
    let error_response: ErrorResponse =
        serde_json::from_str(&body).expect("Unable to deserialise JSON error response.");
    println!(
        "SMS was not able to be sent because: {:?}.",
        error_response.message
    );
}

pub fn handle_success(body: String) {
    let sms_response: SMSResponse =
        serde_json::from_str(&body).expect("Unable to deserialise JSON success response.");
    println!("Your SMS with the body \"{:?}\".", sms_response.body);
}

pub struct SMSSender {
    account_sid: String,
    auth_token: String,
    recipient_number: String,
    sender_number: String,
}

impl SMSSender {
    pub fn new(
        account_sid: impl Into<String>,
        auth_token: impl Into<String>,
        sender_number: impl Into<String>,
        recipient_number: impl Into<String>,
    ) -> Self {
        Self {
            account_sid: account_sid.into(),
            auth_token: auth_token.into(),
            sender_number: sender_number.into(),
            recipient_number: recipient_number.into(),
        }
    }

    pub fn send(&self, message: impl Into<String>) -> Result<(), Error> {
        let client = Client::new();
        let request_params = [
            ("To", &self.recipient_number),
            ("From", &self.sender_number),
            ("Body", &message.into()),
        ];
        let response = client
            .post(format!(
                "https://api.twilio.com/2010-04-01/Accounts/{}/Messages.json",
                &self.account_sid
            ))
            .basic_auth(&self.account_sid, Some(&self.auth_token))
            .form(&request_params)
            .send()?;

        let status = response.status();
        let body = match response.text() {
            Ok(result) => result,
            Err(error) => panic!(
                "Problem extracting the JSON body content. Reason: {:?}",
                error
            ),
        };

        match status {
            StatusCode::BAD_REQUEST => handle_error(body),
            StatusCode::OK => handle_success(body),
            _ => println!("Received status code: {}", status),
        }

        Ok(())
    }
}
