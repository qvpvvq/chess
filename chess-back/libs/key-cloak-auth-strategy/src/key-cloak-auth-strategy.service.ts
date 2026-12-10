import { Injectable, Logger } from '@nestjs/common';
import { ConfigService } from '@nestjs/config';
import { PassportStrategy } from '@nestjs/passport';
import { Strategy } from 'passport-oauth2';
import { KEYCLOAK_STRATEGY_TAG } from 'tags/authStratsTags';
import { KEYCLOAK_CLIENT_SECRET_ENV_TAG, KEYCLOAK_CLIENT_ID_ENV_TAG, KEYCLOAK_PUBLIC_REALM_URL_ENV_TAG, KEYCLOAK_INTERNAL_REALM_URL_ENV_TAG, FRONT_END_URL_ENV_TAG } from 'tags/envGlobalTags';

@Injectable()
export class KeyCloakAuthStrategyService extends PassportStrategy(Strategy, KEYCLOAK_STRATEGY_TAG) {

  private logger = new Logger(KeyCloakAuthStrategyService.name);

  constructor(config: ConfigService) {
    const PublicKeyCloakUrl = `${config.getOrThrow(KEYCLOAK_PUBLIC_REALM_URL_ENV_TAG)}/protocol/openid-connect`;
    const internalKeyCloakUrl = `${config.get(KEYCLOAK_INTERNAL_REALM_URL_ENV_TAG) ?? config.getOrThrow(KEYCLOAK_PUBLIC_REALM_URL_ENV_TAG)}/protocol/openid-connect`

    const frontEndProxyUrl = `${config.getOrThrow(FRONT_END_URL_ENV_TAG)}/api/auth/callback`;
    const keyCloakClientId = config.getOrThrow(KEYCLOAK_CLIENT_ID_ENV_TAG);

    super({
      authorizationURL: `${PublicKeyCloakUrl}/auth`, // открывает браузер
      tokenURL: `${internalKeyCloakUrl}/token`,      // обмен кода на токены
      clientID: keyCloakClientId,
      clientSecret: config.getOrThrow(KEYCLOAK_CLIENT_SECRET_ENV_TAG),
      callbackURL: frontEndProxyUrl,
      scope: ['openid', 'profile', 'email'],
      state: true, // passport сохранит уникальный id этого запроса для поледующей проверки пришедшего callback от keyCloak
      pkce: true,  // pkce - passport сохранит id keyCloak будет его ждать вместе с code для выдачи токена это нужно для верификации кода - что он идет именно от нашего сервиса
    });

    this.logger.debug("KeyCloak strategy is successfully started!")
    this.logger.debug(`proxy - ${frontEndProxyUrl}`)
  }

  // указываем keyCloak через какой провайдер входит юзер. нужно для того чтобы keyCloak редиректнул пользователя на страницу google для подтверждения входа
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
