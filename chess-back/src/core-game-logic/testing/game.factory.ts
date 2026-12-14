
import { Color, GameStatus } from "generated/prisma";
import { GameCommented } from "interfaces/chess.types";
import { Chess } from "chess.js"
import { NAMES, toColor } from "interfaces/chess.types"
import { randomUUID } from "node:crypto"

const startFen = 'rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1';

export const getFiguresFromFenString = (fen: string = startFen) => {

  return new Chess(fen)
    .board()
    .flat()
    .filter((cell) => cell !== null)
    .map((cell) => ({
      id: randomUUID(),
      name: NAMES[cell.type],
      color: toColor(cell.color),
      position: cell.square
    }));
}

const startFigures = getFiguresFromFenString(startFen);

export const makeMockGame = (overrides: Partial<GameCommented> = {}): GameCommented => ({
  comments: [],
  id: 'game-id-1',
  version: 1,
  fen: startFen,
  figures: startFigures,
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
