# claimd

Physical-item redemption NFT platform on Solana. One Token-2022 NFT = one shipment entitlement, with USDC/SOL escrow held in per-NFT vaults until an admin (acting as the fulfillment oracle) confirms delivery. Owners can either redeem directly or delegate the redemption right to another wallet as a gift; refund rights always stay with the original purchaser.

This README assumes you already ran `anchor init claimd` and now want to drop these files into that scaffold and run the suite against a `solana-test-validator` you're running yourself.

---

## 1. Prerequisites

| Tool          | Version                              | Check                |
| ------------- | ------------------------------------ | -------------------- |
| Rust          | 1.75+ (stable)                       | `rustc --version`    |
| Solana CLI    | 1.18.x                               | `solana --version`   |
| Anchor CLI    | **0.30.1** (must match this exactly) | `anchor --version`   |
| Node.js       | 18+                                  | `node --version`     |
| Yarn          | 1.22+                                | `yarn --version`     |

If your Anchor version doesn't match, install via avm:

```bash
cargo install --git https://github.com/coral-xyz/anchor avm --force
avm install 0.30.1
avm use 0.30.1
```

---

## 2. Where each file goes

You already have the standard `anchor init claimd` layout. Copy the files from this bundle into your existing project, **replacing** what's there:

```
claimd/
├── Anchor.toml                         ← REPLACE
├── Cargo.toml                          ← REPLACE (workspace root)
├── package.json                        ← REPLACE
├── tsconfig.json                       ← REPLACE
├── README.md                           ← (this file, optional)
│
├── programs/
│   └── claimd/
│       ├── Cargo.toml                  ← REPLACE (program crate)
│       ├── Xargo.toml                  ← REPLACE
│       └── src/
│           ├── lib.rs                  ← REPLACE
│           ├── constants.rs            ← NEW
│           ├── errors.rs               ← NEW
│           ├── events.rs               ← NEW
│           ├── state/
│           │   ├── mod.rs              ← NEW
│           │   ├── platform_config.rs  ← NEW
│           │   ├── drop.rs             ← NEW
│           │   ├── redemption.rs       ← NEW
│           │   ├── escrow_vault.rs     ← NEW
│           │   └── gift_delegation.rs  ← NEW
│           └── instructions/
│               ├── mod.rs              ← NEW
│               ├── initialize_platform.rs
│               ├── create_drop.rs
│               ├── update_drop.rs
│               ├── pause_drop.rs
│               ├── purchase_drop_sol.rs
│               ├── purchase_drop_usdc.rs
│               ├── create_gift_delegation.rs
│               ├── revoke_gift_delegation.rs
│               ├── claim_gift.rs
│               ├── redeem_nft.rs
│               ├── confirm_delivery.rs
│               ├── release_escrow.rs
│               └── refund_escrow.rs
│
├── tests/
│   ├── claimd.ts                       ← REPLACE the auto-generated stub
│   └── utils.ts                        ← NEW
│
└── migrations/
    └── deploy.ts                       ← REPLACE
```

After copying, install JS deps:

```bash
cd claimd
yarn install
```

---

## 3. Connecting to your already-running local validator

You said you have a local Solana node running. Here's how to point everything at it.

### 3a. Make sure the validator exposes Token-2022

If you started it with `solana-test-validator` on Solana 1.18+, Token-2022 (`TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb`) is built in — you're fine. If you're on an older version, restart it cloning Token-2022 from devnet:

```bash
solana-test-validator --reset \
  --clone TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb \
  --url https://api.devnet.solana.com
```

### 3b. Point the Solana CLI at it

```bash
solana config set --url http://127.0.0.1:8899
solana config get          # confirm RPC URL is localhost:8899
```

### 3c. Make sure your wallet is funded

```bash
solana-keygen new --no-bip39-passphrase   # only if you don't have ~/.config/solana/id.json
solana address                             # your dev wallet
solana airdrop 100                         # 100 SOL on the local validator
solana balance
```

### 3d. Anchor.toml is already set to `Localnet`

In the `Anchor.toml` shipped here:

```toml
[provider]
cluster = "Localnet"
wallet = "~/.config/solana/id.json"
```

`Localnet` means RPC `http://127.0.0.1:8899` and websocket `ws://127.0.0.1:8900` — the defaults `solana-test-validator` listens on. If your validator is running on a different host or port, change `cluster` to a full URL, e.g. `cluster = "http://192.168.1.50:8899"`.

---

## 4. Program ID setup (do this once)

Anchor uses a deterministic program keypair. The placeholder `Claim1111…` in this bundle won't actually work — you need to generate your own and replace it in two places.

```bash
anchor build                  # generates target/deploy/claimd-keypair.json
anchor keys list              # prints something like: claimd: 7xQk...8Zr
```

Take that pubkey and paste it into:

1. `Anchor.toml` — both the `[programs.localnet]` and `[programs.devnet]` lines:

   ```toml
   [programs.localnet]
   claimd = "7xQk...8Zr"
   ```

2. `programs/claimd/src/lib.rs` — the `declare_id!` macro at the top:

   ```rust
   declare_id!("7xQk...8Zr");
   ```

Then rebuild so the embedded ID matches the keypair:

```bash
anchor build
```

If you ever wipe `target/` or `solana-test-validator --reset`, the program keypair stays put — you don't need to redo this. Only redo it if you delete `target/deploy/claimd-keypair.json`.

---

## 5. Deploy to your local validator

With your validator running and CLI pointed at it:

```bash
anchor deploy
```

You should see the program ID echoed back. Verify:

```bash
solana program show <YOUR_PROGRAM_ID>
```

---

## 6. Running tests

There are two modes — pick the one that matches what you're doing.

### Mode A — let Anchor manage its own validator (clean room)

```bash
anchor test
```

This shuts down anything on `:8899`, spins up a fresh `solana-test-validator`, deploys, runs the suite, then tears it down. Easiest for CI / quick checks.

### Mode B — use your already-running validator (what you asked for)

Don't let Anchor touch your validator. Do this:

```bash
# one-time per validator session: deploy
anchor deploy

# run tests against the validator that's already up
anchor test --skip-local-validator --skip-deploy
```

Flags:
- `--skip-local-validator` — Anchor won't try to start/kill its own.
- `--skip-deploy` — Anchor won't redeploy (you already did it). Drop this flag the first run.
- `--skip-build` — add this if you haven't changed Rust code and want to save 30s.

**Heads up:** the test suite uses fresh keypairs per test, but the `PlatformConfig` PDA is initialized once and reused. If you re-run tests against the same validator, the second run will fail at `initialize_platform` with "already in use." Either:

- restart your validator with `solana-test-validator --reset`, or
- modify the `before()` hook in `tests/claimd.ts` to skip init if the config account already exists.

For day-to-day iteration, **Mode A is less hassle** — it always starts clean.

---

## 7. What the tests cover

`tests/claimd.ts` exercises:

- platform init (and rejects double-init)
- `create_drop` / `update_drop` / `pause_drop` (incl. non-admin rejection)
- `purchase_drop_sol` (incl. paused-drop and sold-out paths)
- `purchase_drop_usdc` (using a Token-2022 USDC mint created at runtime)
- gift lifecycle: create → owner-frozen → revoke → re-delegate → claim → delegate redeems
- `redeem_nft` permanently freezes; second redemption rejected
- `confirm_delivery` → `release_escrow` (SOL path, lamports land in treasury)
- `refund_escrow` (USDC path, refund forced to `original_purchaser`)
- release-after-refund is blocked

`tests/utils.ts` has the PDA helpers and a `createUsdcMint()` that mints a Token-2022 mock USDC for the suite.

---

## 8. Common issues

**"Program failed to deploy: account too small"**
You're on an older Solana CLI. Upgrade: `sh -c "$(curl -sSfL https://release.solana.com/stable/install)"`.

**"Error: AnchorError caused by account: token_program. Error Code: InvalidProgramId"**
You're passing the legacy SPL Token program where Token-2022 is expected (or vice-versa). Token-2022 is `TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb`; the ATAs for Token-2022 mints must be derived with the Token-2022 program ID, not the legacy one. `tests/utils.ts` has a helper `ata2022()` for this.

**"signature verification failed"** when running tests in Mode B
Your dev wallet ran out of SOL after many test cycles. `solana airdrop 100` and re-run.

**`anchor keys list` shows the placeholder**
You forgot to run `anchor build` first — the keypair gets generated on first build.

**Tests pass under `anchor test` but fail under `--skip-local-validator`**
Usually a leftover `PlatformConfig` PDA from a previous run. Restart the validator with `--reset`.

---

## 9. Architecture quick-reference

PDA seeds:

| Account            | Seeds                             |
| ------------------ | --------------------------------- |
| `PlatformConfig`   | `["config"]`                      |
| `Drop`             | `["drop", drop_id_le_bytes]`      |
| `Redemption`       | `["redemption", mint]`            |
| `EscrowVault`      | `["vault", mint]`                 |
| `GiftDelegation`   | `["gift", mint]`                  |

NFT mint settings:
- decimals = 0, supply = 1, mint authority revoked after the single mint
- freeze authority = `Redemption` PDA → program controls all freezes
- gift delegation freezes the owner's ATA via Token-2022 `FreezeAccount` CPI; revoke thaws; redemption freezes permanently

Escrow:
- per-NFT `EscrowVault` PDA — for SOL it holds lamports directly; for USDC it owns a Token-2022 ATA
- `release_escrow` → treasury, only after `confirm_delivery`
- `refund_escrow` → forced to `original_purchaser` regardless of who currently holds the NFT

Knowing those seeds and the freeze-authority arrangement is enough to read the rest of the code.
