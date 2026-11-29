
import * as splToken from "@solana/spl-token";

console.log("WEEK 9: VERIFY DEPOSIT TRANSACTION");

const connection = pg.connection;

const assetMint = new web3.PublicKey(
  "DRTtM7jbkQTzocaftfm489T6m68F9ATSGbj7wAbEsweZ"
);

const shareMint = new web3.PublicKey(
  "2dJjpMRJBMnaBw27PavYUaYMyXthQnMw9HodzzGsGvTt"
);

const admin = pg.wallet.publicKey;

const assetAta = await splToken.getAssociatedTokenAddress(
  assetMint,
  admin
);

const shareAta = await splToken.getAssociatedTokenAddress(
  shareMint,
  admin
);

const signature =
  "4GKLpyYanY9VyZEsENupxyksN4xh1wTLRFBhDpxL29eBsu1E1SKcuRV8GQoBnp1aWetu21Ju8WnauCrM8voTi2wa";

try {
  const tx = await connection.getTransaction(signature, {
    commitment: "confirmed",
    maxSupportedTransactionVersion: 0
  });

  console.log("TRANSACTION FOUND:", !!tx);

  if (tx) {
    console.log("Transaction error:", tx.meta?.err);
    console.log("Execution logs:");
    console.log(tx.meta?.logMessages);

    console.log("Pre-token balances:");
    console.log(tx.meta?.preTokenBalances);

    console.log("Post-token balances:");
    console.log(tx.meta?.postTokenBalances);
  }

  const assetAccount = await splToken.getAccount(
    connection,
    assetAta,
    "confirmed"
  );

  const shareAccount = await splToken.getAccount(
    connection,
    shareAta,
    "confirmed"
  );

  const assetMintInfo = await splToken.getMint(
    connection,
    assetMint,
    "confirmed"
  );

  const shareMintInfo = await splToken.getMint(
    connection,
    shareMint,
    "confirmed"
  );

  console.log("CURRENT ASSET BALANCE:",
    assetAccount.amount.toString()
  );

  console.log("CURRENT SHARE BALANCE:",
    shareAccount.amount.toString()
  );

  console.log("ASSET MINT SUPPLY:",
    assetMintInfo.supply.toString()
  );

  console.log("SHARE MINT SUPPLY:",
    shareMintInfo.supply.toString()
  );

} catch (error) {
  console.error("VERIFICATION FAILED:", error);
}
