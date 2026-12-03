import { Injectable, Logger } from '@nestjs/common';
import { ConfigService } from '@nestjs/config';
import { PassportStrategy } from '@nestjs/passport';
import { Strategy } from 'passport-oauth2';
import { KEYCLOAK_STRATEGY_TAG } from 'tags/authStratsTags';
import { APP_URL_ENV_TAG, JWT_ISSUER_ENV_TAG, KEYCLOAK_CLIENT_SECRET_ENV_TAG } from 'tags/envGlobalTags';

@Injectable()
export class KeyCloakAuthStrategyService extends PassportStrategy(Strategy, KEYCLOAK_STRATEGY_TAG) {

  private logger = new Logger(KeyCloakAuthStrategyService.name);

  constructor(config: ConfigService) {
    const keyCloakUrl = `${config.getOrThrow(JWT_ISSUER_ENV_TAG)}/protocol/openid-connect`;
    const appUrl = `${config.getOrThrow(APP_URL_ENV_TAG)}/auth/callback`;

    super({
      authorizationURL: `${keyCloakUrl}/auth`,
      tokenURL: `${keyCloakUrl}/token`,
      clientID: '4ess-client',
      clientSecret: config.getOrThrow(KEYCLOAK_CLIENT_SECRET_ENV_TAG),
      callbackURL: appUrl,
      scope: ['openid', 'profile', 'email'],
      state: true,          // стратегия сама ставит и проверяет state (нужна session)
      pkce: true,           // при pkce тоже нужна session
    });

    this.logger.debug("KeyCloak strategy is successfully started!")
  }

  authorizationParams() {
    return { kc_idp_hint: 'google' };
  }

  async validate(accessToken: string, refreshToken: string, params: any) {

    return {
      accessToken,
      refreshToken,
    }
  }
}
