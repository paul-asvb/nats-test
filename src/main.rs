use anyhow::Result;
use async_nats::Client;
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::sleep;
use tracing::{info, warn};

#[derive(Serialize, Deserialize, Debug)]
struct Message {
    id: u64,
    content: String,
    timestamp: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    
    info!("Starting NATS client...");
    
    let client = async_nats::connect("nats://localhost:4222").await?;
    
    tokio::spawn(subscriber_task(client.clone()));
    
    publisher_task(client).await?;
    
    Ok(())
}

async fn publisher_task(client: Client) -> Result<()> {
    let subject = "demo.messages";
    
    for i in 1..=10 {
        let message = Message {
            id: i,
            content: format!("Hello NATS #{}", i),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs(),
        };
        
        let payload = serde_json::to_vec(&message)?;
        client.publish(subject, payload.into()).await?;
        
        info!("Published message: {:?}", message);
        sleep(Duration::from_secs(2)).await;
    }
    
    sleep(Duration::from_secs(5)).await;
    Ok(())
}

async fn subscriber_task(client: Client) {
    let subject = "demo.messages";
    
    match client.subscribe(subject).await {
        Ok(mut subscription) => {
            info!("Subscribed to subject: {}", subject);
            
            while let Some(message) = subscription.next().await {
                match serde_json::from_slice::<Message>(&message.payload) {
                    Ok(msg) => info!("Received message: {:?}", msg),
                    Err(e) => warn!("Failed to deserialize message: {}", e),
                }
            }
        }
        Err(e) => warn!("Failed to subscribe: {}", e),
    }
}