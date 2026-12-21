import { ApiProperty, ApiPropertyOptional } from '@nestjs/swagger';
import { IsIn, IsOptional, IsString } from 'class-validator';

export class MoveDto {
  @ApiProperty({
    description: 'Клетка, откуда ходит фигура (например, e2)',
    example: 'e2',
  })
  @IsString()
  from: string;

  @ApiProperty({
    description: 'Клетка, куда ходит фигура (например, e4)',
    example: 'e4',
  })
  @IsString()
  to: string;

  @ApiPropertyOptional({
    description: 'Фигура в которую пешка может превратиться',
    enum: ['q', 'r', 'b', 'n'],
    example: 'q',
  })
  @IsOptional()
  @IsIn(['q', 'r', 'b', 'n'])
  promotion?: 'q' | 'r' | 'b' | 'n';
}
