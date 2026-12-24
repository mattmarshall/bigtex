#!/usr/bin/env bash
# Verify the translation bridge: the tangled adder produced a C AST with a
# FunctionDecl for `add` (the input rules_lang's C→Rust pipeline consumes).
set -euo pipefail
AST="$1"
echo "=== AST (head) ==="
head -c 400 "$AST"; echo
grep -q '"kind":"FunctionDecl"' "$AST" || grep -q '"kind": "FunctionDecl"' "$AST"
grep -q '"name":"add"' "$AST" || grep -q '"name": "add"' "$AST"
echo "WEB_TRANSLATE OK"
