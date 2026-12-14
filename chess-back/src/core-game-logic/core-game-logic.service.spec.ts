
import { CoreGameLogicService } from "./core-game-logic.service"
import { PrismaService } from "src/prisma/prisma.service"
import { Color, Game, GameStatus, moveRole } from "generated/prisma"
import { Test } from "@nestjs/testing"
import { OutboxService } from "src/outbox/outbox.service"
import { getFiguresFromFenString, makeMockGame } from "./testing/game.factory"


describe('CoreGameLogicService makeAMove scenario', () => {
  let service: CoreGameLogicService;
  let mockedPrisma: any
  let trans: any
  let outbox: { enqueue: jest.Mock }
  let baseGame: Game

  beforeEach(async () => {
    trans = {
      game: {
        update: jest.fn().mockImplementation(({ data }) => ({
          ...baseGame!,
          ...data,
          version: baseGame!.version + 1,
          moves: []
        }))
      },
      move: {
        create: jest.fn().mockImplementation(({ data }) => ({
          id: 'move-1',
          role: moveRole.USER,
          ...data
        })),
        findMany: jest.fn().mockResolvedValue([]),
        findUnique: jest.fn().mockResolvedValue(null)
      }
    }

    mockedPrisma = {
      game: { findUnique: jest.fn() },
      $transaction: jest.fn((cb) => cb(trans))
    };

    outbox = { enqueue: jest.fn() }

    const module = await Test.createTestingModule({
      providers: [
        CoreGameLogicService,
        { provide: PrismaService, useValue: mockedPrisma },
        { provide: OutboxService, useValue: outbox }
      ]
    }).compile();

    service = module.get(CoreGameLogicService);
  })

  it('Совершает простой ход пешки e2-e4', async () => {
    const figures = getFiguresFromFenString();
    baseGame = makeMockGame({ figures });

    mockedPrisma.game.findUnique.mockResolvedValue(baseGame);

    // берем e2 пешку
    const pawnE2 = figures.find((f) => f.position === 'e2')

    const res = await service.makeAMove(baseGame.id, { from: 'e2', to: 'e4' })

    // берем вернувшиеся фигуры
    const resFigures = res.game.figures as unknown as typeof figures;

    expect(res.san).toBe('e4');
    expect(res.captured).toBeNull();
    expect(res.game.fen).toBe('rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1');
    expect(res.game.turn).toBe(Color.BLACK);
    expect(res.game.status).toBe(GameStatus.active);

    // проверка что пешка переместилась и теперь e2 пуста
    expect(resFigures.find(f => f.id === pawnE2?.id)?.position).toBe('e4')
    expect(resFigures.find(f => f.position === 'e2')).toBe(undefined);

  })

  it('Пешка ест пешку', async () => {
    const fen = 'rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 2';
    const figures = getFiguresFromFenString(fen);

    baseGame = makeMockGame({ fen, figures });

    mockedPrisma.game.findUnique.mockResolvedValue(baseGame);

    const pawnE4White = figures.find((f) => f.position === 'e4');
    const pawnD5Black = figures.find((f) => f.position === 'd5');

    const res = await service.makeAMove(baseGame.id, { from: 'e4', to: 'd5' });

    const resFigures = res.game.figures as unknown as typeof figures;

    expect(res.game.fen).toBe('rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 2');
    expect(res.captured?.id).toBe(pawnD5Black?.id);
    expect(resFigures.find((f) => f.id === pawnE4White?.id)?.position).toBe('d5');
    expect(resFigures.find((f) => f.id === pawnD5Black?.id)?.position).toBeNull();
  });

  it('Королева белых - мат королю Qb8#', async () => {
    const fen = '7k/R7/8/8/8/8/8/1Q2K3 w - - 0 1';
    const figures = getFiguresFromFenString(fen);
    baseGame = makeMockGame({ fen, figures });

    mockedPrisma.game.findUnique.mockResolvedValue(baseGame);

    const res = await service.makeAMove(baseGame.id, { from: 'b1', to: 'b8' });

    expect(res.san).toBe('Qb8#');
    expect(res.game.status).toBe(GameStatus.checkmate);
    expect(res.game.winner).toBe(Color.WHITE);

    expect(trans.game.update).toHaveBeenCalledWith(
      expect.objectContaining({
        data: expect.objectContaining({
          status: GameStatus.checkmate, // проверка что конец игры по факту записался в бд
          winner: Color.WHITE
        })
      })
    )
  })
})
