
import { Color, GameStatus } from "generated/prisma";
import { GameCommented } from "interfaces/chess.types";

export const makeMockGame = (overrides: Partial<GameCommented> = {}): GameCommented => ({
  comments: [],
  id: 'game-id-1',
  version: 1,
  fen: 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1',
  figures: {},
  turn: Color.WHITE,
  status: GameStatus.active,
  aiColor: Color.BLACK,
  winner: null,
  persona: null,
  createdAt: new Date('2026-01-01T00:00:00Z'),
  updated: new Date('2026-01-01T00:00:00Z'),
  playerId: 'user-1',
  ...overrides
})
