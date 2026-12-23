use std::{clone, fmt::format};

use crate::service::nats::get_nats_client;
use async_nats::Client;
use chess_core::{AppError, ParsedGame};
use contracts::{ANALYSIS_REQUEST_SUBJECT, NatsAnalysisResponse};
use futures_util::StreamExt;

pub async fn listen_analysis_subject(nats: &Client) -> Result<(), AppError> {
    let mut subscriber = nats
        .subscribe(ANALYSIS_REQUEST_SUBJECT)
        .await
        .map_err(|e| AppError::NatsError(format!("Invalid subject: {e}")))?;

    while let Some(msg) = subscriber.next().await {
        let request: ParsedGame = match msg.payload.as_ref().try_into() {
            Ok(r) => r,
            Err(e) => {
                if let Some(reply) = msg.reply.clone() {
                    if let Ok(payload) = Vec::<u8>::try_from(NatsAnalysisResponse::Error {
                        message: format!("Invalid request: {e}"),
                    }) {
                        if let Err(e) = nats.publish(reply, payload.into()).await {
                            tracing::warn!(
                                "Falied to publish error message to {:?}: {}",
                                msg.reply,
                                e
                            )
                        };
                    }
                }
                continue;
            }
        };

        nats_analysis(request)
    }

    Ok(())
}
