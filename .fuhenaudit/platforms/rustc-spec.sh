#!/bin/sh
# The rustc wrapper for the spec targets.
#
# Cargo does not forward RUST_TARGET_PATH from its own environment to the
# compiler it spawns, so a target named after a custom specification cannot
# resolve from the plan environment alone. This wrapper sets it before exec,
# resolving the specifications directory from its own location so the tree
# stays movable.
set -e
root=$(cd "$(dirname "$0")/../.." && pwd)
RUST_TARGET_PATH="$root/.fuhenaudit/specs"
export RUST_TARGET_PATH
exec rustc "$@"
