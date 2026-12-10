import { NestFactory } from '@nestjs/core';
import { AppModule } from './app.module';
import { ValidationPipe } from '@nestjs/common';
import { NestExpressApplication } from '@nestjs/platform-express';
import cookieParser from 'cookie-parser';
import { FRONT_END_URL_ENV_TAG, SESSION_SECRET_ENV_TAG } from 'tags/envGlobalTags';
import session from 'express-session';

const PORT = process.env.PORT ?? 3007;
const FRONT_ENT = process.env[FRONT_END_URL_ENV_TAG];
const SESSION_SECRET_CODE = process.env[SESSION_SECRET_ENV_TAG];

async function bootstrap() {
  const app = await NestFactory.create<NestExpressApplication>(AppModule);

  app.use(cookieParser())
  app.set('trust proxy', true);
  app.use(
    session({
      secret: SESSION_SECRET_CODE!,
      resave: false,
      saveUninitialized: false,
      cookie: {
        httpOnly: true,
        sameSite: 'lax',
        maxAge: 10 * 60 * 1000,
        secure: false
      }
    })
  );

  // class-validator class-transformer
  app.useGlobalPipes(
    new ValidationPipe({
      whitelist: true,
      forbidNonWhitelisted: true,
      forbidUnknownValues: true,
      transform: true,
    }),
  );

  app.enableCors({ origin: FRONT_ENT });

  await app.listen(PORT, () => {
    console.log(
      `le application is currently running on http://localhost:${PORT}`,
    );
  });
}
bootstrap();
