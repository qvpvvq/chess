/*
  Warnings:

  - The `evalCp` column on the `Move` table would be dropped and recreated. This will lead to data loss if there is data in the column.
  - Added the required column `playerId` to the `Game` table without a default value. This is not possible if the table is not empty.

*/
-- AlterTable
ALTER TABLE "Game" ADD COLUMN     "playerId" TEXT NOT NULL;

-- AlterTable
ALTER TABLE "Move" DROP COLUMN "evalCp",
ADD COLUMN     "evalCp" INTEGER;

-- CreateTable
CREATE TABLE "Player" (
    "id" TEXT NOT NULL,
    "elo" INTEGER NOT NULL DEFAULT 1200,

    CONSTRAINT "Player_pkey" PRIMARY KEY ("id")
);

-- AddForeignKey
ALTER TABLE "Game" ADD CONSTRAINT "Game_playerId_fkey" FOREIGN KEY ("playerId") REFERENCES "Player"("id") ON DELETE CASCADE ON UPDATE CASCADE;
