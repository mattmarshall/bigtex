import Lake
open Lake DSL

-- Dep-free workspace: our WEB/CWEB model imports only Lean 4 core. The
-- lakefile exists solely so rules_lean's `lake.workspace` extension can
-- download the pinned toolchain and expose :lean_toolchain_def.
package cwebLean where
