#!/usr/bin/env bash

set -e

echo ""
echo "========================================"
echo "Killing previous validator"
echo "========================================"

pkill -f solana-test-validator || true

sleep 1

echo ""
echo "========================================"
echo "Starting validator"
echo "========================================"

rm -rf test-ledger

solana-test-validator \
  --reset \
  --quiet \
  > validator.log 2>&1 &

sleep 5

echo ""
echo "========================================"
echo "Building anchor program"
echo "========================================"

anchor build

echo ""
echo "========================================"
echo "Deploying program"
echo "========================================"

anchor deploy

# PROGRAM_ID=$(solana address -k target/deploy/claimd-keypair.json)

# echo ""
# echo "========================================"
# echo "Program deployed:"
# echo "$PROGRAM_ID"
# echo "========================================"

export CLAIMD_PROGRAM_ID=$PROGRAM_ID

export SOLANA_RPC_URL=http://127.0.0.1:8899
export SOLANA_WS_URL=ws://127.0.0.1:8900

export DATABASE_URL=postgres://postgres:postgres@localhost/claimd

export JWT_SECRET=dev-secret

export SHIPPING_ENCRYPTION_KEY=0000000000000000000000000000000000000000000000000000000000000000
anchor test

solana airdrop 100 8Yt6UPyLLna18LwfDMzrNLtCmqXmpi9BotdYMkSSwWNF --url localhost

echo ""
echo "========================================"
echo "Running backend"
echo "========================================"

cargo run
