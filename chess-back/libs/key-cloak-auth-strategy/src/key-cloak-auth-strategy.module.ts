import { Global, Module } from '@nestjs/common';
import { KeyCloakAuthStrategyService } from './key-cloak-auth-strategy.service';

@Global()
@Module({
  providers: [KeyCloakAuthStrategyService],
  exports: [KeyCloakAuthStrategyService],
})
export class KeyCloakAuthStrategyModule {}
