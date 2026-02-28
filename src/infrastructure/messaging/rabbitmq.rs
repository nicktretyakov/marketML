use lapin::{Connection, ConnectionProperties, Channel, BasicPublishOptions, BasicProperties};
use serde::Serialize;

pub struct RabbitMQPublisher {
    connection: Connection,
    channel: Channel,
}

impl RabbitMQPublisher {
    pub async fn connect(uri: &str) -> Result<Self, lapin::Error> {
        let connection = Connection::connect(uri, ConnectionProperties::default()).await?;
        let channel = connection.create_channel().await?;
        Ok(Self { connection, channel })
    }
    
    pub async fn publish<T: Serialize>(&self, exchange: &str, routing_key: &str, message: &T) -> Result<(), lapin::Error> {
        let payload = serde_json::to_vec(message)?;
        
        self.channel
            .basic_publish(
                exchange,
                routing_key,
                BasicPublishOptions::default(),
                payload,
                BasicProperties::default(),
            )
            .await?
            .await?;
            
        Ok(())
    }
}