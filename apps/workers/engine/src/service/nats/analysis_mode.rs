use crate::core::models::AppState;
use async_nats::Client;
use chess_core::{AppError, ParsedGame};
use contracts::{ANALYSIS_REQUEST_SUBJECT, MoveAnalysis, NatsAnalysisResponse};
use futures_util::StreamExt;
use tokio::sync::mpsc;

const ANALYSIS_QUEUE_GROUP: &str = "analysis-workers";

async fn publish_response(
    nats: &Client,
    reply: async_nats::Subject,
    response: NatsAnalysisResponse,
) -> Result<(), AppError> {
    let payload: Vec<u8> = response.try_into()?;
    nats.publish(reply, payload.into())
        .await
        .map_err(|e| AppError::NatsError(format!("Failed to publish analysis response: {e}")))?;
    nats.flush()
        .await
        .map_err(|e| AppError::NatsError(format!("Failed to flush analysis response: {e}")))
}

async fn send_response(
    nats: &Client,
    reply: async_nats::Subject,
    response: NatsAnalysisResponse,
) -> bool {
    match publish_response(nats, reply, response).await {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!("Failed to publish analysis response: {e}");
            false
        }
    }
}

async fn send_error(nats: &Client, reply: async_nats::Subject, message: impl Into<String>) -> bool {
    send_response(
        nats,
        reply,
        NatsAnalysisResponse::Error {
            message: message.into(),
        },
    )
    .await
}

pub async fn listen_analysis_subject(nats: &Client, state: AppState) -> Result<(), AppError> {
    let mut subscriber = nats
        .queue_subscribe(ANALYSIS_REQUEST_SUBJECT, ANALYSIS_QUEUE_GROUP.to_string())
        .await
        .map_err(|e| AppError::NatsError(format!("Invalid subject: {e}")))?;

    while let Some(msg) = subscriber.next().await {
        let request: ParsedGame = match msg.payload.as_ref().try_into() {
            Ok(r) => r,
            Err(e) => {
                if let Some(reply) = msg.reply.clone() {
                    tracing::error!(inbox = %reply, "Invalid analysis request: {e}");
                    send_error(nats, reply, format!("Invalid request: {e}")).await;
                } else {
                    tracing::error!("Invalid analysis request without reply subject: {e}");
                }
                continue;
            }
        };
        let Some(reply) = msg.reply.clone() else {
            tracing::warn!("Request without reply subject, ignoring");
            continue;
        };

        let total_moves = request.moves.len();
        if total_moves == 0 {
            tracing::error!(inbox = %reply, "Analysis request has no moves");
            send_error(nats, reply, "Game has no moves to analyze").await;
            continue;
        }

        let (tx, mut rx) = mpsc::channel::<MoveAnalysis>(1);
        let state = state.clone();
        let analysis_task = tokio::spawn(async move {
            let mut engine = state.lock().await;
            engine.analyze_from_uci(request.moves, tx).await
        });

        let mut reply_available = true;
        {
            while let Some(analysis) = rx.recv().await {
                let response = if analysis.ply == total_moves {
                    NatsAnalysisResponse::Final { result: analysis }
                } else {
                    NatsAnalysisResponse::Progress { result: analysis }
                };
                if !send_response(nats, reply.clone(), response).await {
                    reply_available = false;
                    break;
                }
            }
        }
        drop(rx);
        match analysis_task.await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                tracing::error!(inbox = %reply, "Analysis failed: {e}");
                if reply_available {
                    send_error(nats, reply, e.to_string()).await;
                }
            }
            Err(e) => {
                tracing::error!(inbox = %reply, "Analysis task failed: {e}");
                if reply_available {
                    send_error(nats, reply, "Analysis task failed").await;
                }
            }
        }
    }

    Ok(())
}
