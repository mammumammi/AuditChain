#!/usr/bin/env bash
# Revert zombienet + chain spec changes from the auditChain pallet fix.
set -euo pipefail
cd "$(dirname "$0")"

if [[ -f zombienet.toml.bak-revert ]]; then
	cp zombienet.toml.bak-revert zombienet.toml
	echo "Restored zombienet.toml from zombienet.toml.bak-revert"
else
	echo "No zombienet.toml.bak-revert found; skip zombienet restore"
fi

if [[ -f auditchain_chain_spec.json.bak-revert ]]; then
	cp auditchain_chain_spec.json.bak-revert auditchain_chain_spec.json
	echo "Restored auditchain_chain_spec.json"
elif [[ -f auditchain_chain_spec.json ]]; then
	rm -f auditchain_chain_spec.json
	echo "Removed auditchain_chain_spec.json (was added by fix)"
fi

echo "Done. Restart zombienet if it is running."
