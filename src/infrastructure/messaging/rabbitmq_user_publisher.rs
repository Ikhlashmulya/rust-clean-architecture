use async_trait::async_trait;
use lapin::{
    BasicProperties, Channel, Confirmation, Connection, ConnectionProperties, ExchangeKind,
    options::{
        BasicPublishOptions, ConfirmSelectOptions, ExchangeDeclareOptions, QueueBindOptions,
        QueueDeclareOptions,
    },
    types::FieldTable,
};

use crate::application::{
    error::AppError,
    messaging::user_publisher::{USER_CREATED_TOPIC, UserCreatedEvent, UserPublisher},
};

const EXCHANGE: &str = "users";

pub struct RabbitMqUserPublisher {
    _connection: Connection,
    channel: Channel,
}

impl RabbitMqUserPublisher {
    pub async fn new(url: &str) -> Result<Self, lapin::Error> {
        let connection = Connection::connect(url, ConnectionProperties::default()).await?;
        let channel = connection.create_channel().await?;
        channel
            .exchange_declare(
                EXCHANGE.into(),
                ExchangeKind::Topic,
                ExchangeDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                FieldTable::default(),
            )
            .await?;
        channel
            .queue_declare(
                USER_CREATED_TOPIC.into(),
                QueueDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                FieldTable::default(),
            )
            .await?;
        channel
            .queue_bind(
                USER_CREATED_TOPIC.into(),
                EXCHANGE.into(),
                USER_CREATED_TOPIC.into(),
                QueueBindOptions::default(),
                FieldTable::default(),
            )
            .await?;
        channel
            .confirm_select(ConfirmSelectOptions::default())
            .await?;
        Ok(Self {
            _connection: connection,
            channel,
        })
    }
}

#[async_trait]
impl UserPublisher for RabbitMqUserPublisher {
    async fn publish_created(&self, event: UserCreatedEvent) -> Result<(), AppError> {
        let payload =
            serde_json::to_vec(&event).map_err(|err| AppError::Internal(err.to_string()))?;
        let confirmation = self
            .channel
            .basic_publish(
                EXCHANGE.into(),
                USER_CREATED_TOPIC.into(),
                BasicPublishOptions {
                    mandatory: true,
                    ..Default::default()
                },
                &payload,
                BasicProperties::default()
                    .with_content_type("application/json".into())
                    .with_type(USER_CREATED_TOPIC.into())
                    .with_delivery_mode(2),
            )
            .await
            .map_err(publish_error)?
            .await
            .map_err(publish_error)?;

        match confirmation {
            Confirmation::Ack(None) => Ok(()),
            _ => Err(AppError::Internal(
                "RabbitMQ did not accept user.created event".into(),
            )),
        }
    }
}

fn publish_error(err: lapin::Error) -> AppError {
    tracing::error!(error = %err, "failed to publish user.created event");
    AppError::Internal("failed to publish user.created event".into())
}
