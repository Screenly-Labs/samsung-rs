#!/bin/sh
# Print the crate version from Cargo.toml.
#
# Cargo.toml is the single source of truth for the version: the release
# tag is it with a `v` in front, and the container tags are derived from
# the tag. The release workflow's tag guard reads it through this script
# rather than a second copy of the regex.
set -eu

root="$(dirname "$0")/.."
version="$(
    sed -n '/^\[package\]/,/^\[/{s/^version = "\(.*\)"/\1/p;}' \
        "${root}/Cargo.toml"
)"

if [ -z "${version}" ]; then
    echo "could not read the package version from ${root}/Cargo.toml" >&2
    exit 1
fi

printf '%s\n' "${version}"
