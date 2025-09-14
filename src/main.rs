use dotenv::dotenv;
use dotenv_codegen::dotenv;
use reqwest::{Error, StatusCode, blocking::Client};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct SMSResponse {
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
struct SubresourceUris {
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
struct ErrorResponse {
    code: u16,
    message: String,
    more_info: String,
    status: u16,
}

fn handle_error(body: String) {
    let error_response: ErrorResponse =
        serde_json::from_str(&body).expect("Unable to deserialise JSON error response.");
    println!(
        "SMS was not able to be sent because: {:?}.",
        error_response.message
    );
}

fn handle_success(body: String) {
    let sms_response: SMSResponse =
        serde_json::from_str(&body).expect("Unable to deserialise JSON success response.");
    println!("Your SMS with the body \"{:?}\".", sms_response.body);
}

fn main() -> Result<(), Error> {
    dotenv().ok();

    let client = Client::new();
    let request_params = [
        ("To", dotenv!("RECIPIENT_PHONE_NUMBER")),
        ("From", dotenv!("TWILIO_PHONE_NUMBER")),
        ("Body", "G'day from Rust and Twilio"),
    ];
    let response = client
        .post(format!(
            "https://api.twilio.com/2010-04-01/Accounts/{}/Messages.json",
            dotenv!("TWILIO_ACCOUNT_SID")
        ))
        .basic_auth(
            dotenv!("TWILIO_ACCOUNT_SID"),
            Some(dotenv!("TWILIO_AUTH_TOKEN")),
        )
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
