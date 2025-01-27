// run with `cargo run --bin misc_test`
use koios_sdk::Client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a new client with default configuration
    let client = Client::new()?;

    // Get the current tip of the blockchain
    let tip = client.get_tip().await?;

    // Print the result
    println!("Current tip: {:?}", tip);

    Ok(())
}
