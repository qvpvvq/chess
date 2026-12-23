import { CoreGameLogicController } from "./core-game-logic.controller"
import { Test } from '@nestjs/testing';
import { CoreGameLogicService } from "./core-game-logic.service";
import { AuthGuard } from "@nestjs/passport";
import { JWT_GUARD_TAG } from "tags/authStratsTags";
import { makeMockGame } from "./testing/game.factory";
import { ChessEventsService } from "./chess-events.service";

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
  let service: jest.Mocked<Pick<CoreGameLogicService, 'startGame'>>

  beforeEach(async () => {
    service = { startGame: jest.fn() }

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

  describe('startGameScenario', () => {
    const user = { userId: 'unique_random_string_1', username: 'someUserName' };
    const req = { user };

    it('Передает req.user в сервис и возвращает начатую игру', async () => {
      const game = makeMockGame({ playerId: user.userId });
      service.startGame.mockResolvedValue(game);

      const res = await controller.startGame(req);

      expect(service.startGame).toHaveBeenCalledWith(user);
      expect(res).toBe(game);
    });
  });
})
