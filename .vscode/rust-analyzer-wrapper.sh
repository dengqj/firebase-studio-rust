#!/usr/bin/env bash
# This script is a wrapper that launches rust-analyzer inside the correct Nix environment.
nix develop --command rust-analyzer "$@"
