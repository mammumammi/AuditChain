import json
import base64

# Refresh WASM in auditchain_chain_spec.json after rebuilding the runtime.
# Run: python3 update_spec.py  (from this directory)
with open("auditchain_chain_spec.json") as f:
    d = json.load(f)

with open("../../target/release/wbuild/parachain-template-runtime/parachain_template_runtime.wasm", "rb") as f:
    wasm_bytes = f.read()

wasm_hex = "0x" + wasm_bytes.hex()
d['genesis']['runtimeGenesis']['code'] = wasm_hex

patch = d['genesis']['runtimeGenesis']['patch']
if 'auditChain' in patch:
    del patch['auditChain']

with open("auditchain_chain_spec.json", "w") as f:
    json.dump(d, f)
print("Updated auditchain_chain_spec.json with new WASM!")
