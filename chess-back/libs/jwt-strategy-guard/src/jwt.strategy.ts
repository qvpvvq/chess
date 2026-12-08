import { Injectable, Logger } from "@nestjs/common";
import { ConfigService } from "@nestjs/config";
import { PassportStrategy } from "@nestjs/passport";
import { ExtractJwt, Strategy } from "passport-jwt"
import { KEYCLOAK_REALM_URL_ENV_TAG } from "tags/envGlobalTags";
import { passportJwtSecret } from 'jwks-rsa'
import { JWT_GUARD_TAG } from "tags/authStratsTags";
import { Request } from 'express';

export interface UserPayload {
  userId: string, // id пользователя из KeyCloak
  username: string
}

@Injectable()
export class JwtStrategy extends PassportStrategy(Strategy, JWT_GUARD_TAG) {
  private logger = new Logger(JwtStrategy.name);

  constructor(config: ConfigService) {
    const jwtTokenIssuer = config.getOrThrow<string>(KEYCLOAK_REALM_URL_ENV_TAG)

    super({
      jwtFromRequest: ExtractJwt.fromExtractors([
        (req: Request) => req?.cookies?.access_token ?? null,
      ]),
      issuer: jwtTokenIssuer,
      algorithms: ['RS256'],
      secretOrKeyProvider: passportJwtSecret({
        jwksUri: `${jwtTokenIssuer}/protocol/openid-connect/certs`,
        cache: true,
        rateLimit: true
      })
    })

    this.logger.debug("Jwt successfully started!")
  }

  validate(payload: any): UserPayload {
    return {
      userId: payload.sub, // id пользователя из KeyCloak
      username: payload.preferred_username
    }
  }
}
