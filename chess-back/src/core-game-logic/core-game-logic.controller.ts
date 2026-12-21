import { Body, Controller, Get, Logger, Param, Post, Req, Sse, UseGuards } from '@nestjs/common';
import { CoreGameLogicService } from './core-game-logic.service';
import { MoveDto } from './dto/move.dto';
import { interval, map, merge } from 'rxjs';
import { ChessEventsService } from './chess-events.service';
import { AuthGuard } from '@nestjs/passport';
import { JWT_GUARD_TAG } from 'tags/authStratsTags';
import { ApiOperation, ApiResponse } from '@nestjs/swagger';

@Controller('chess')
export class CoreGameLogicController {
  private logger = new Logger(CoreGameLogicController.name);

  constructor(
    private readonly service: CoreGameLogicService,
    private events: ChessEventsService,
  ) {}


  @Post('start')
  @ApiOperation({ summary: 'Начать игру' })
  @ApiResponse({ status: 201, description: 'Игра успешно создана' })
  @UseGuards(AuthGuard(JWT_GUARD_TAG))
  startGame(@Req() req) {
    return this.service.startGame(req.user);
  }

  @Post(':id/move')
  @ApiOperation({ summary: 'Совершить ход' })
  @ApiResponse({ status: 201, description: 'Ход сделан'})
  makeAMove(@Param('id') id: string, @Body() dto: MoveDto) {
    return this.service.makeAMove(id, dto);
  }

  @Get('/game/:id')
  @ApiOperation({ summary: 'Получить игру по ID' })
  getGameInfo(@Param('id') id: string) {
    return this.service.getWholeGame(id);
  }

  @Sse('/game/:id/events')
  @ApiOperation({ summary: 'События ответного хода (только игра с Stockfish)' })
  async stream(@Param('id') gameid: string) {
    await this.service.getWholeGame(gameid);
    const ping = interval(25_000).pipe(
      map(() => ({ type: 'ping', data: '' }) as MessageEvent),
    );

    return merge(this.events.stream(gameid), ping);
  }
}
