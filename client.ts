import * as anchor from "@coral-xyz/anchor";
import type { LiquidityVault } from "../target/types/liquidity_vault";

// Read-only verification of the confirmed Week 10 Withdraw transaction.
// This script does NOT submit another withdrawal.
anchor.setProvider(anchor.AnchorProvider.env());

const program = anchor.workspace.LiquidityVault as anchor.Program<LiquidityVault>;
const signature =
  "2YaaBkzobSFvTEgzY2u8TnHhxLhVGo2AP7mUNS2dCedddzme58brPcHXN22AFE4yZNWbD1FA9RNxmRxec3PWuk6k";

async function main(): Promise<void> {
  const tx = await program.provider.connection.getTransaction(signature, {
    commitment: "confirmed",
    maxSupportedTransactionVersion: 0,
  });

  if (!tx) {
    console.log("Транзакция пока не найдена. Проверьте RPC и подпись.");
    return;
  }

  console.log("Подпись:", signature);
  console.log("Слот:", tx.slot);
  console.log("Ошибка транзакции:", tx.meta?.err ?? null);
  console.log("Логи программы:");
  for (const line of tx.meta?.logMessages ?? []) console.log(line);

  console.log("Изменения токен-балансов:");
  const before = tx.meta?.preTokenBalances ?? [];
  const after = tx.meta?.postTokenBalances ?? [];

  for (const pre of before) {
    const post = after.find((item) => item.accountIndex === pre.accountIndex);
    console.log({
      accountIndex: pre.accountIndex,
      mint: pre.mint,
      owner: pre.owner,
      before: pre.uiTokenAmount.uiAmountString,
      after: post?.uiTokenAmount.uiAmountString ?? "0",
    });
  }

  console.log("Внутренние инструкции:", tx.meta?.innerInstructions);
}

main().catch((error) => {
  console.error("Ошибка проверки транзакции:", error);
  process.exitCode = 1;
});
