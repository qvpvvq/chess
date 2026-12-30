use crate::core::models::{Eval, Move};
use chess_core::{AppError, ParsedMove};
use contracts::MoveAnalysis;
use stockfish::{EvalType, Stockfish};
pub struct Analyzer {
    engine: Stockfish,
}
use tokio::sync::mpsc;
impl Analyzer {
    pub fn new(path_to_engine: &str) -> Result<Self, AppError> {
        let mut engine = Stockfish::new(path_to_engine)
            .map_err(|e| AppError::EngineError(format!("failed to create engine instance: {e}")))?;
        engine.set_depth(15);
        engine
            .set_hash(64)
            .map_err(|e| AppError::EngineError(format!("failed to set hash limit {e}")))?;
        engine.set_threads(1).map_err(|e| {
            AppError::EngineError(format!("failed to set stockfish's thread limit {e}"))
        })?;
        Ok(Self { engine })
    }
    pub async fn analyze_from_uci(
        &mut self,
        moves: Vec<ParsedMove>,
        tx: mpsc::Sender<MoveAnalysis>,
    ) -> Result<(), AppError> {
        if moves.is_empty() {
            return Ok(());
        }

        self.engine
            .reset_position()
            .map_err(|_| AppError::EngineError("Не удалось сбросить позицию".to_string()))?;
        let start = std::time::Instant::now();
        let mut prev = self.engine.go().map_err(|e| {
            AppError::EngineError(format!("Движку не удалось проанализировать позицию: {e}"))
        })?;
        tracing::debug!(elapsed = ?start.elapsed(), "initial go() completed");

        for (i, mv) in moves.into_iter().enumerate() {
            let uci_move = mv.move_uci;
            self.engine
                .play_move(&uci_move)
                .map_err(|e| AppError::EngineError(format!("Ошибка движка: {e}")))?;
            let start = std::time::Instant::now();
            let current = self.engine.go().map_err(|e| {
                AppError::EngineError(format!("Движку не удалось проанализировать ход: {e}"))
            })?;
            tracing::debug!(ply = i + 1, elapsed = ?start.elapsed(), "go() completed");

            let best_move = prev.best_move().to_string();
            let move_rate = current.eval().value();
            let eval = match current.eval().eval_type() {
                EvalType::Centipawn => Eval::Cp(move_rate),
                EvalType::Mate => Eval::Mate(move_rate),
            };

            let result = MoveAnalysis {
                ply: i + 1,
                chessmove: ParsedMove::new(uci_move, mv.move_san),
                best_move,
                eval: eval.into(),
            };

            tracing::debug!(
                move_number = result.ply.div_ceil(2),
                ply = result.ply,
                chessmove = %result.chessmove.move_uci,
                best_move = %result.best_move,
                eval = ?result.eval,
                "move analyzed"
            );
            tx.send(result).await.map_err(|e| {
                AppError::EngineError(format!("Канал анализа закрыт: получатель отключился. {e}"))
            })?;
            prev = current;
        }
        Ok(())
    }

    pub fn get_move_from_fen(&mut self, fen: String) -> Result<(Move, Eval), AppError> {
        self.engine
            .set_fen_position(&fen)
            .map_err(|e| AppError::EngineError(e.to_string()))?;
        let engine_move = self
            .engine
            .go()
            .map_err(|e| AppError::EngineError(e.to_string()))?;
        let best_move = engine_move.best_move().to_owned();

        let eval_value = engine_move.eval().value();
        let eval: Eval = match &engine_move.eval().eval_type() {
            EvalType::Centipawn => Eval::Cp(eval_value),
            EvalType::Mate => Eval::Mate(eval_value),
        };
        Ok((best_move, eval))
    }
}
