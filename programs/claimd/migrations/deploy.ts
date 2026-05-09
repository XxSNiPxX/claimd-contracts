// Migrations are an early feature. Currently they're nothing more than this
// single deploy script that's invoked from the CLI, injecting a provider
// configured from the workspace's Anchor.toml.

const anchor = require("@coral-xyz/anchor");

module.exports = async function (provider: anchor.AnchorProvider) {
  // Configure client to use the provider.
  anchor.setProvider(provider);

  // Add your deploy script here.
  // Typically you'd call `initialize_platform` here once after `anchor deploy`,
  // for example:
  //
  //   const program = anchor.workspace.Claimd as anchor.Program;
  //   const [configPda] = anchor.web3.PublicKey.findProgramAddressSync(
  //     [Buffer.from("config")],
  //     program.programId,
  //   );
  //   await program.methods
  //     .initializePlatform(treasuryPubkey, usdcMintPubkey)
  //     .accounts({ config: configPda, authority: provider.wallet.publicKey })
  //     .rpc();
};
