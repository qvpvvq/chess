import { Global, Module } from '@nestjs/common';
import { JwtStrategy } from './jwt.strategy';
import { ConfigModule } from '@nestjs/config';
import { PassportModule } from '@nestjs/passport';

@Global()
@Module({
  imports: [
    ConfigModule.forRoot({
      isGlobal: true,
      envFilePath: '.env'
    }),
    PassportModule
  ],
  providers: [JwtStrategy],
  exports: [JwtStrategy],
})
export class JwtStrategyGuardModule {}
