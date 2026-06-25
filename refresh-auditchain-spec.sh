#!/usr/bin/env bash
# Regenerate auditchain_chain_spec.json from the already-built runtime WASM.
# Does not rebuild Rust or change toolchains.
set -euo pipefail
cd "$(dirname "$0")"

WASM="../../target/release/wbuild/parachain-template-runtime/parachain_template_runtime.wasm"
if [[ ! -f "$WASM" ]]; then
	echo "Missing runtime WASM: $WASM"
	echo "Build the runtime first (from polkadot-sdk root):"
	echo "  cargo build --release -p parachain-template-runtime"
	exit 1
fi

if [[ -f auditchain_chain_spec.json ]]; then
	cp auditchain_chain_spec.json auditchain_chain_spec.json.bak-revert
fi

chain-spec-builder create \
	--relay-chain rococo-local \
	--para-id 1000 \
	--chain-name AuditChain \
	--chain-id auditchain-local \
	-t local \
	--runtime "$WASM" \
	named-preset development

mv -f chain_spec.json auditchain_chain_spec.json
echo "Wrote auditchain_chain_spec.json ($(wc -c < auditchain_chain_spec.json) bytes)"
