#!/usr/bin/env bash
# =============================================================================
# generate-raw-spec.sh
# Generates the raw auditchain chain spec from auditchain_chain_spec.json
# and re-exports genesis-state + genesis-wasm for parachain registration.
#
# Run from the templates/parachain directory (or anywhere — uses cd dirname).
# =============================================================================
set -euo pipefail
cd "$(dirname "$0")"

# Resolve the node binary relative to this file's location
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

PARA_NODE="$REPO_ROOT/target/release/polkadot-omni-node"
PLAIN_SPEC="auditchain_chain_spec.json"
RAW_SPEC="auditchain_raw_chain_spec.json"
GENESIS_STATE="para-state"
GENESIS_WASM="para-wasm"

# ---------------------------------------------------------------------------
# 1. Verify the node binary exists
# ---------------------------------------------------------------------------
if [[ ! -f "$PARA_NODE" ]]; then
  echo "❌  Node binary not found: $PARA_NODE"
  echo "    Build with: cargo build --release -p polkadot-omni-node"
  exit 1
fi
echo "✅  Using node binary: $PARA_NODE"

# Verify input spec exists
if [[ ! -f "$PLAIN_SPEC" ]]; then
  echo "❌  Input spec not found: $PLAIN_SPEC"
  exit 1
fi
echo "✅  Input spec: $PLAIN_SPEC ($(wc -c < "$PLAIN_SPEC" | xargs) bytes)"

# ---------------------------------------------------------------------------
# 2. Backup existing raw spec (if any)
# ---------------------------------------------------------------------------
if [[ -f "$RAW_SPEC" ]]; then
  cp "$RAW_SPEC" "${RAW_SPEC}.bak-$(date +%Y%m%d-%H%M%S)"
  echo "📦  Backed up existing raw spec → ${RAW_SPEC}.bak-*"
fi

# ---------------------------------------------------------------------------
# 3. Generate raw chain spec from the plain auditchain spec
# ---------------------------------------------------------------------------
echo ""
echo "🔄  Generating raw chain spec from $PLAIN_SPEC ..."
"$PARA_NODE" build-spec \
  --chain "$PLAIN_SPEC" \
  --raw \
  --disable-default-bootnode \
  > "$RAW_SPEC"

echo "✅  Raw spec written to: $RAW_SPEC ($(wc -c < "$RAW_SPEC" | xargs) bytes)"

# ---------------------------------------------------------------------------
# 4. Export genesis state (para-state / genesis head)
# ---------------------------------------------------------------------------
echo ""
echo "🔄  Exporting genesis state ..."
"$PARA_NODE" export-genesis-state \
  --chain "$RAW_SPEC" \
  > "$GENESIS_STATE"

echo "✅  Genesis state written to: $GENESIS_STATE"
cat "$GENESIS_STATE"

# ---------------------------------------------------------------------------
# 5. Export genesis WASM (para-wasm / validation code)
# ---------------------------------------------------------------------------
echo ""
echo "🔄  Exporting genesis WASM ..."
"$PARA_NODE" export-genesis-wasm \
  --chain "$RAW_SPEC" \
  > "$GENESIS_WASM"

echo "✅  Genesis WASM written to: $GENESIS_WASM ($(wc -c < "$GENESIS_WASM" | xargs) bytes)"

# ---------------------------------------------------------------------------
# 6. Summary
# ---------------------------------------------------------------------------
echo ""
echo "============================================================"
echo "  AuditChain Registration Files Ready"
echo "============================================================"
echo "  Raw Spec       : $(pwd)/$RAW_SPEC"
echo "  Genesis State  : $(pwd)/$GENESIS_STATE"
echo "  Genesis WASM   : $(pwd)/$GENESIS_WASM"
echo ""
echo "  ➡  Use these in Polkadot-JS Apps:"
echo "     Network → Parachains → Parathreads → + Parathread"
echo "     ParaID  : see your reserved ParaID"
echo "     wasm    : $GENESIS_WASM"
echo "     initial : $GENESIS_STATE"
echo "============================================================"
