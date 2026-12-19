#!/usr/bin/env bash
# Prints the release name of the version in Cargo.toml, e.g. v0.1.0.
set -euo pipefail
sed -n 's/^version = "\(.*\)"$/v\1/p' Cargo.toml | head -n 1
