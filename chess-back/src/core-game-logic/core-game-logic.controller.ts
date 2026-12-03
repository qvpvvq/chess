import { Body, Controller, Get, Logger, Param, Post, Req, Sse, UseGuards } from '@nestjs/common';
import { CoreGameLogicService } from './core-game-logic.service';
import { MoveDto } from './dto/move.dto';
import { interval, map, merge } from 'rxjs';
import { ChessEventsService } from './chess-events.service';
import { AuthGuard } from '@nestjs/passport';
import { JWT_GUARD_TAG } from 'tags/authStratsTags';

@Controller('chess')
export class CoreGameLogicController {
  private logger = new Logger(CoreGameLogicController.name);

  constructor(
    private readonly service: CoreGameLogicService,
    private events: ChessEventsService,
  ) {}

  @Post('start')
  @UseGuards(AuthGuard(JWT_GUARD_TAG))
  startGame(@Req() req) {
    return this.service.startGame(req.user);
  }

  @Post(':id/move')
  makeAMove(@Param('id') id: string, @Body() dto: MoveDto) {
    return this.service.makeAMove(id, dto);
  }

  @Get('/game/:id')
  getGameInfo(@Param('id') id: string) {
    return this.service.getWholeGame(id);
  }

  @Sse('/game/:id/events')
  async stream(@Param('id') gameid: string) {
    await this.service.getWholeGame(gameid);
    const ping = interval(25_000).pipe(
      map(() => ({ type: 'ping', data: '' }) as MessageEvent),
    );

    return merge(this.events.stream(gameid), ping);
  }
}
