use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use commonware_utils::from_hex_formatted;
use ssz::Decode;
use std::fs;
use summit_types::checkpoint::Checkpoint;
use summit_types::consensus_state::ConsensusState;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Fetch and save a checkpoint from the RPC endpoint
    GetCheckpoint {
        /// Base URL (e.g., http://localhost:3030 or localhost:3030)
        #[arg(long)]
        url: String,

        /// Output file path to save the checkpoint
        #[arg(long)]
        output: String,
    },
    /// Get the latest height from the RPC endpoint
    GetLatestHeight {
        /// Base URL (e.g., http://localhost:3030 or localhost:3030)
        #[arg(long)]
        url: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    match args.command {
        Command::GetCheckpoint { url, output } => {
            get_checkpoint(&url, &output).await?;
        }
        Command::GetLatestHeight { url } => {
            let height = get_latest_height(&url).await?;
            println!("{}", height);
        }
    }

    Ok(())
}

async fn get_checkpoint(base_url: &str, output: &str) -> Result<()> {
    // Ensure base_url has http:// prefix
    let base_url = if base_url.starts_with("http://") || base_url.starts_with("https://") {
        base_url.to_string()
    } else {
        format!("http://{}", base_url)
    };

    let url = format!("{}/get_checkpoint", base_url);
    println!("Fetching checkpoint from: {}", url);

    // Fetch the checkpoint as hex-encoded string
    let response = reqwest::get(&url)
        .await
        .context("Failed to fetch checkpoint from URL")?;

    if !response.status().is_success() {
        return Err(anyhow::anyhow!(
            "Failed to fetch checkpoint: HTTP {}",
            response.status()
        ));
    }

    let hex_str = response
        .text()
        .await
        .context("Failed to read response body")?;
    println!("Received checkpoint (hex): {} bytes", hex_str.len() / 2);

    // Decode hex string to bytes
    let checkpoint_bytes = from_hex_formatted(&hex_str)
        .ok_or_else(|| anyhow::anyhow!("Failed to decode hex checkpoint"))?;

    println!("Decoded checkpoint: {} bytes", checkpoint_bytes.len());

    // Verify the checkpoint can be parsed
    let checkpoint = Checkpoint::from_ssz_bytes(&checkpoint_bytes)
        .map_err(|e| anyhow::anyhow!("Failed to parse checkpoint: {:?}", e))?;
    let state = ConsensusState::try_from(&checkpoint).context("Failed to parse consensus state")?;

    println!("Checkpoint parsed successfully!");
    println!("  Height: {}", state.latest_height);

    // Write the raw bytes to disk
    fs::write(output, &checkpoint_bytes).context("Failed to write checkpoint to disk")?;

    println!("Checkpoint saved to: {}", output);

    Ok(())
}

async fn get_latest_height(base_url: &str) -> Result<u64> {
    // Ensure base_url has http:// prefix
    let base_url = if base_url.starts_with("http://") || base_url.starts_with("https://") {
        base_url.to_string()
    } else {
        format!("http://{}", base_url)
    };

    let url = format!("{}/get_latest_height", base_url);
    let response = reqwest::get(&url)
        .await
        .context("Failed to fetch latest height")?
        .text()
        .await
        .context("Failed to read response")?;
    println!("{response:?}"); 
    response.parse().context("Failed to parse height as u64")
}
