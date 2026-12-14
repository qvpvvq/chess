import { CoreGameLogicController } from "./core-game-logic.controller"
import { Test } from '@nestjs/testing';
import { CoreGameLogicService } from "./core-game-logic.service";
import { AuthGuard } from "@nestjs/passport";
import { JWT_GUARD_TAG } from "tags/authStratsTags";
import { makeMockGame } from "./testing/game.factory";
import { ChessEventsService } from "./chess-events.service";
import { MoveDto } from "./dto/move.dto";
import { ResolvedMove } from "interfaces/chess.types";
import { Color } from "generated/prisma";

jest.mock('@nestjs/passport', () => {
  const guards = new Map<string, any>();
  return {
    AuthGuard: (name: string) => {
      if (!guards.has(name)) guards.set(name, class MockAuthGuard {});
      return guards.get(name);
    },
  };
});

describe('MainController', () => {
  let controller: CoreGameLogicController
  let service: jest.Mocked<Pick<CoreGameLogicService, 'startGame' | 'makeAMove'>>

  beforeEach(async () => {
    service = { startGame: jest.fn(), makeAMove: jest.fn() }

    const module = await Test.createTestingModule({
      controllers: [CoreGameLogicController],
      providers: [
        { provide: CoreGameLogicService, useValue: service },
        { provide: ChessEventsService, useValue: {} }
      ],
    })
      .overrideGuard(AuthGuard(JWT_GUARD_TAG))
      .useValue({ canActivate: () => true })
      .compile();

    controller = module.get(CoreGameLogicController);
  })

  describe('makeAmoveScenatrio', () => {
    const gameId = 'id-of-some-game';
    const body: MoveDto = { from: 'e2', to: 'e4' }

    it('Вызывает service с корректными данными и делает ход', async () => {
      const mockedFen = 'rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1';
      const game = makeMockGame({ playerId: 'some-player-id1', fen: mockedFen, turn: Color.BLACK, version: 2 })
      const serviceResult: ResolvedMove = { san: 'e4', captured: null, game };
      service.makeAMove.mockResolvedValue(serviceResult)

      const res = await controller.makeAMove(gameId, body)

      expect(service.makeAMove).toHaveBeenCalledWith(gameId, body);
      expect(res).toBe(serviceResult);
      expect(res.captured).toBe(null);
      expect(res.san).toBe(serviceResult.san);
      expect(res.game.fen).toBe(serviceResult.game.fen);
      expect(res.game.version).toBe(serviceResult.game.version)
      expect(res.game.turn).toBe(serviceResult.game.turn);
    })
  })

  describe('startGameScenario', () => {
    const user = { userId: 'unique_random_string_1', username: 'someUserName' };
    const req = { user };

    it('Передает req.user в сервис и возвращает начатую игру', async () => {
      const game = makeMockGame({ playerId: user.userId });
      service.startGame.mockResolvedValue(game);   // arrange

      const res = await controller.startGame(req); // act

      expect(service.startGame).toHaveBeenCalledWith(user); // assert
      expect(res).toBe(game);                               // assert
    });
  });
})
