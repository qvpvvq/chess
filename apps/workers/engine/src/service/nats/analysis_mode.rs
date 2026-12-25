use crate::core::models::AppState;
use async_nats::Client;
use chess_core::{AppError, ParsedGame};
use contracts::{ANALYSIS_REQUEST_SUBJECT, MoveAnalysis, NatsAnalysisResponse};
use futures_util::StreamExt;
use std::sync::Arc;
use tokio::sync::mpsc;
pub async fn listen_analysis_subject(nats: &Client, state: AppState) -> Result<(), AppError> {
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
        let Some(reply) = msg.reply.clone() else {
            tracing::warn!("Request without reply subject, ignoring");
            continue;
        };
        let (tx, mut rx) = mpsc::channel::<MoveAnalysis>(1);
        let state = Arc::clone(&state);
        let analysis_task = tokio::spawn(async move {
            let mut engine = state.lock().await;
            if let Err(e) = engine.analyze_from_uci(request.moves, tx).await {
                tracing::error!("Ошибка анализа: {e}");
            }
        });

        while let Some(analysis) = rx.recv().await {
            let response = NatsAnalysisResponse::Progress { result: analysis };
            let payload: Vec<u8> = response.try_into().unwrap();
            if let Err(e) = nats.publish(reply.clone(), payload.into()).await {
                tracing::error!("publish failed: {e}");
                break;
            }
            if let Err(e) = nats.flush().await {
                tracing::error!("flush failed: {e}");
                break;
            }
        }

        // Только ПОСЛЕ закрытия канала ждём задачу
        match analysis_task.await {
            Ok(()) => tracing::info!("analysis task completed"),
            Err(e) => tracing::error!("analysis task panicked: {e}"),
        }
    }

    Ok(())
}
