#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CLUSTER="${1:-devnet}"
SKIP_TESTS=0
WEB_ONLY=0
SYNC_PROGRAM_ID=0

for arg in "$@"; do
  case "$arg" in
    --skip-tests) SKIP_TESTS=1 ;;
    --web-only) WEB_ONLY=1 ;;
    --sync-program-id) SYNC_PROGRAM_ID=1 ;;
    localnet|devnet|mainnet-beta) CLUSTER="$arg" ;;
  esac
done

case "$CLUSTER" in
  localnet) RPC_URL="http://127.0.0.1:8899" ;;
  devnet) RPC_URL="https://api.devnet.solana.com" ;;
  mainnet-beta) RPC_URL="https://api.mainnet-beta.solana.com" ;;
  *)
    echo "Usage: ./deploy.sh [localnet|devnet|mainnet-beta] [--skip-tests] [--web-only] [--sync-program-id]"
    exit 1
    ;;
esac

echo "=== [1/6] Checking toolchain & SolTum configuration ($CLUSTER) ==="
command -v cargo >/dev/null || { echo "Missing cargo"; exit 1; }
command -v solana >/dev/null || { echo "Missing solana CLI"; exit 1; }
command -v npx >/dev/null || { echo "Missing npx"; exit 1; }

if [[ "$SYNC_PROGRAM_ID" -eq 1 && -f "$ROOT_DIR/target/deploy/soltum_vault-keypair.json" ]]; then
  PROG_ID="$(solana-keygen pubkey "$ROOT_DIR/target/deploy/soltum_vault-keypair.json")"
  echo "Syncing declare_id! & Anchor.toml to $PROG_ID..."
  sed -i '' "s|declare_id!(\"[^\"]*\")|declare_id!(\"$PROG_ID\")|" "$ROOT_DIR/programs/soltum-vault/src/lib.rs"
  sed -i '' "s|soltum_vault = \"[^\"]*\"|soltum_vault = \"$PROG_ID\"|g" "$ROOT_DIR/Anchor.toml"
fi

echo "=== [2/6] Building Solana SBF ELF (target/deploy/soltum_vault.so) ==="
cd "$ROOT_DIR"
cargo build-sbf --manifest-path programs/soltum-vault/Cargo.toml
ls -lh "$ROOT_DIR/target/deploy/soltum_vault.so"

echo "=== [3/6] Bundling client-side Post-Quantum FRI-STARK Prover (apps/web/pq-stark.js) ==="
cd "$ROOT_DIR/apps/api"
./node_modules/.bin/esbuild src/crypto/pqZkStark.ts \
  --bundle --format=iife --global-name=SolTumPqStark \
  --outfile="$ROOT_DIR/apps/web/pq-stark.js" --minify
node --check "$ROOT_DIR/apps/web/pq-stark.js"
node --check "$ROOT_DIR/apps/web/explore.js"

if [[ "$SKIP_TESTS" -eq 0 ]]; then
  echo "=== [4/6] Running Rust Anchor + Cryptographic STARK & TypeScript Vitest Suites ==="
  cd "$ROOT_DIR"
  cargo test --manifest-path programs/soltum-vault/Cargo.toml
  cd "$ROOT_DIR/apps/api"
  npm test
else
  echo "=== [4/6] Skipping test suites (--skip-tests) ==="
fi

if [[ "$WEB_ONLY" -eq 0 ]]; then
  echo "=== [5/6] Deploying Solana Program ($CLUSTER -> $RPC_URL) ==="
  DEPLOYER_KEYPAIR="$HOME/.config/solana/id.json"
  if [[ "$CLUSTER" == "mainnet-beta" && -f "$HOME/.config/solana/mainnet-deployer.json" ]]; then
    DEPLOYER_KEYPAIR="$HOME/.config/solana/mainnet-deployer.json"
  fi
  echo "Deployer pubkey ($CLUSTER): $(solana-keygen pubkey "$DEPLOYER_KEYPAIR")"
  BAL="$(solana balance "$DEPLOYER_KEYPAIR" --url "$RPC_URL" 2>/dev/null | awk '{print $1}' || echo "0")"
  echo "Deployer balance on $CLUSTER: ${BAL} SOL"
  if python3 -c "import sys; sys.exit(0 if float('${BAL:-0}') >= 6.6 else 1)"; then
    cd "$ROOT_DIR"
    solana program deploy "$ROOT_DIR/target/deploy/soltum_vault.so" \
      --program-id "$ROOT_DIR/target/deploy/soltum_vault-keypair.json" \
      --keypair "$DEPLOYER_KEYPAIR" \
      --url "$RPC_URL" \
      --with-compute-unit-price 1000
    DEPLOYED_ID="$(solana-keygen pubkey "$ROOT_DIR/target/deploy/soltum_vault-keypair.json")"
    echo "Solana program deployed: $DEPLOYED_ID ($CLUSTER)"
    echo "To make immutable forever (Bitcoin-style zero-owner): solana program set-upgrade-authority $DEPLOYED_ID --final --keypair $DEPLOYER_KEYPAIR --url $RPC_URL"
  else
    echo "Skipping on-chain Solana deploy: wallet needs ~6.6 SOL transient balance during deploy (~3.24 SOL permanent net rent after buffer refund for the ~464KB binary; current: ${BAL:-0} SOL)."
    echo "Fund deployer with 'solana airdrop 5 --url devnet' or transfer SOL, then re-run './deploy.sh $CLUSTER'."
  fi
else
  echo "=== [5/6] Skipping Solana L1 deploy (--web-only) ==="
fi

echo "=== [6/6] Deploying SolTum API Worker & Pages Frontend ==="
cd "$ROOT_DIR/apps/api"
npx wrangler deploy
cd "$ROOT_DIR"
npx wrangler pages deploy apps/web --project-name soltum

echo "=== Live Health Verification ==="
curl -sS "https://soltum-3v6.pages.dev/api/health"
echo ""
curl -sS "https://soltum-3v6.pages.dev/api/chain/status" | head -c 380
echo ""
echo "SolTum single-command production pipeline finished cleanly."
