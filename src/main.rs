#[cfg(feature = "bin-deps")]
use clap::Parser;

#[cfg(feature = "bin-deps")]
use dotenv::dotenv;

#[cfg(feature = "bin-deps")]
use dotenv_codegen::dotenv as dotenv_var;

#[cfg(feature = "bin-deps")]
use sendsms::SMSSender;

#[cfg(feature = "bin-deps")]
#[derive(Parser)]
struct Cli {
    message: Option<String>,
}

#[cfg(feature = "bin-deps")]
fn main() {
    dotenv().ok();

    let message = Cli::parse()
        .message
        .unwrap_or("G'day from Rust and Twilio".to_string());

    let _ = SMSSender::new(
        dotenv_var!("TWILIO_ACCOUNT_SID"),
        dotenv_var!("TWILIO_AUTH_TOKEN"),
        dotenv_var!("TWILIO_PHONE_NUMBER"),
        dotenv_var!("RECIPIENT_PHONE_NUMBER"),
    )
    .send(message);
}

#[cfg(not(feature = "bin-deps"))]
fn main() {
    eprintln!("The binary requires the `bin-deps` feature. Run with:");
    eprintln!("    cargo run --features bin-deps --bin sendsms");
}
