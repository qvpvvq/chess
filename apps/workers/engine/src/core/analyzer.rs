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
        self.engine
            .reset_position()
            .map_err(|_| AppError::EngineError("Не удалось сбросить позицию".to_string()))?;
        for (i, mv) in moves.into_iter().enumerate() {
            let uci_move = mv.move_uci;
            let start = std::time::Instant::now();
            let engine_output = self.engine.go().map_err(|e| {
                AppError::EngineError(format!("Движку не удалось проанализировать ход: {e}"))
            })?;
            let elapsed = start.elapsed();
            tracing::info!("go() took {:?}", elapsed);
            self.engine
                .play_move(&uci_move)
                .map_err(|e| AppError::EngineError(format!("Ошибка движка: {e}")))?;
            let engine_output_after_move = self.engine.go().map_err(|e| {
                AppError::EngineError(format!("Движку не удалось проанализировать ход: {e}"))
            })?;
            println!("Сходило");

            let best_move = engine_output.best_move().to_string();
            let move_rate = engine_output_after_move.eval().value();
            let eval = match engine_output_after_move.eval().eval_type() {
                EvalType::Centipawn => Eval::Cp(move_rate),
                EvalType::Mate => Eval::Mate(move_rate),
            };

            let result = MoveAnalysis {
                ply: i + 1,
                chessmove: ParsedMove::new(uci_move, mv.move_san),
                best_move,
                eval: eval.into(),
            };

            println!(
                " {} ход, {} полуход: {} | Лучший ход: {} | Оценка позиции белых: {:?}",
                result.ply.div_ceil(2),
                result.ply,
                result.chessmove.move_uci,
                result.best_move,
                result.eval
            );
            tx.send(result).await.map_err(|e| {
                AppError::EngineError(format!("Канал анализа закрыт: получатель отключился. {e}"))
            })?;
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
