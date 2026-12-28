#!/usr/bin/env bash
set -euo pipefail

usage() {
  echo "Usage: $0 <vMAJOR.MINOR.PATCH>" >&2
  exit 2
}

if [[ $# -ne 1 ]]; then
  usage
fi

tag="$1"

if [[ ! "$tag" =~ ^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
  echo "Invalid release tag: $tag" >&2
  echo "Expected a stable semantic version such as v1.0.0." >&2
  exit 1
fi

echo "${tag#v}"
