
console.log("Initializing SPL Token accounts...");

const programId = pg.program.programId;
const admin = pg.wallet.publicKey;

// Vault PDA
const [vaultPda] = web3.PublicKey.findProgramAddressSync(
  [Buffer.from("vault")],
  programId
);

// Asset Mint PDA
const [assetMintPda] = web3.PublicKey.findProgramAddressSync(
  [Buffer.from("asset_mint")],
  programId
);

// Share Mint PDA
const [shareMintPda] = web3.PublicKey.findProgramAddressSync(
  [Buffer.from("share_mint")],
  programId
);

// SPL Token Program
const tokenProgram = new web3.PublicKey(
  "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
);

// Associated Token Program
const associatedTokenProgram = new web3.PublicKey(
  "ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL"
);

// Derive Token Vault ATA
const [tokenVaultPda] = web3.PublicKey.findProgramAddressSync(
  [
    vaultPda.toBuffer(),
    tokenProgram.toBuffer(),
    assetMintPda.toBuffer()
  ],
  associatedTokenProgram
);

console.log("Vault:", vaultPda.toString());
console.log("Asset Mint:", assetMintPda.toString());
console.log("Share Mint:", shareMintPda.toString());
console.log("Token Vault:", tokenVaultPda.toString());

try {
  const tx = await pg.program.methods
    .initializeTokenAccounts()
    .accounts({
      vault: vaultPda,
      admin: admin,
      assetMint: assetMintPda,
      shareMint: shareMintPda,
      tokenVault: tokenVaultPda,
      tokenProgram: tokenProgram,
      associatedTokenProgram: associatedTokenProgram,
      systemProgram: web3.SystemProgram.programId,
    })
    .rpc();

  console.log("SPL Token accounts initialized!");
  console.log("Transaction:", tx);
  console.log(
    "Explorer:",
    `https://explorer.solana.com/tx/${tx}?cluster=devnet`
  );
} catch (error) {
  console.error("Initialization failed:", error);
}
