import { Controller, Get, Logger, Req, Res, UseGuards } from '@nestjs/common';
import { ConfigService } from '@nestjs/config';
import { AuthGuard } from '@nestjs/passport';
import { KEYCLOAK_STRATEGY_TAG } from 'tags/authStratsTags';
import { FRONT_END_URL_ENV_TAG } from 'tags/envGlobalTags';

const ACCESS_MAX_AGE_MS = 5 * 60 * 1000;
const REFRESH_MAX_AGE_MS = 30 * 60 * 1000;

@Controller('auth')
export class AuthController {
  private logger = new Logger(AuthController.name);

  constructor(private config: ConfigService) {}

  @Get('login')
  @UseGuards(AuthGuard(KEYCLOAK_STRATEGY_TAG))
  login() {}

  // keycloak callback func - возвращает нам accessToken
  @Get('callback')
  @UseGuards(AuthGuard(KEYCLOAK_STRATEGY_TAG))
  async callback(@Req() req, @Res() res) {
    this.logger.debug("keyCloak callback accepted")
    const { accessToken, refreshToken } = req.user;

    res.cookie('access_token', accessToken, { httpOnly: true, sameSite: 'lax', maxAge: ACCESS_MAX_AGE_MS});
    res.cookie('refresh_token', refreshToken, { httpOnly: true, sameSite: 'lax', maxAge: REFRESH_MAX_AGE_MS, path: '/api/auth/refresh' });
    res.redirect(this.config.getOrThrow(FRONT_END_URL_ENV_TAG));
  }
}
