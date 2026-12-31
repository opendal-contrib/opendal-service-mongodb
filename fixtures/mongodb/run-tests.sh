#!/usr/bin/env bash
# Copyright 2026 opendal-contrib authors
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
FIXTURE_DIR="$ROOT_DIR/fixtures/mongodb"

usage() {
  echo "usage: $0 [mongodb|gridfs] [no-auth|basic-auth]" >&2
  exit 2
}

if [[ $# -eq 0 ]]; then
  for service in mongodb gridfs; do
    for auth in no-auth basic-auth; do
      "$0" "$service" "$auth"
    done
  done
  exit 0
fi

[[ $# -eq 2 ]] || usage

service="$1"
auth="$2"
case "$service" in
  mongodb|gridfs) ;;
  *) usage ;;
esac
case "$auth" in
  no-auth|basic-auth) ;;
  *) usage ;;
esac

compose_file="$FIXTURE_DIR/docker-compose-${auth}.yml"
if [[ ! -f "$compose_file" ]]; then
  echo "missing compose file: $compose_file" >&2
  exit 1
fi

port="$(python3 - <<'PY'
import socket

with socket.socket() as sock:
    sock.bind(("127.0.0.1", 0))
    print(sock.getsockname()[1])
PY
)"
project="opendal-mongodb-${service}-${auth}-$$-$(date +%s)"
run_id="$(date +%s)-$$"
if [[ "$auth" == "basic-auth" ]]; then
  run_root="/opendal-test-${run_id}/a//./b"
else
  run_root="/opendal-test-${run_id}/"
fi

run_compose() {
  (
    cd "$FIXTURE_DIR"
    MONGODB_PORT="$port" docker compose -f "$compose_file" -p "$project" "$@"
  )
}

cleanup() {
  local status=$?
  local down_output
  trap - EXIT INT TERM HUP
  if [[ $status -ne 0 ]]; then
    run_compose logs --no-color --tail=200 >&2 || true
  fi
  if ! down_output="$(run_compose down --volumes --remove-orphans --timeout 10 2>&1)"; then
    echo "failed to stop Compose project ${project}:" >&2
    printf '%s\n' "$down_output" >&2
    run_compose ps >&2 || true
    if [[ $status -eq 0 ]]; then
      status=1
    fi
  fi
  exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
trap 'exit 129' HUP

run_compose up -d --wait --wait-timeout 180

case "$auth" in
  no-auth)
    connection_string="mongodb://127.0.0.1:${port}"
    ;;
  basic-auth)
    connection_string="mongodb://root:example@127.0.0.1:${port}/admin"
    ;;
esac

export OPENDAL_MONGODB_CONNECTION_STRING="$connection_string"
export OPENDAL_MONGODB_DATABASE=demo
export OPENDAL_MONGODB_COLLECTION=demo
export OPENDAL_MONGODB_ROOT="$run_root"

if [[ "$auth" == "basic-auth" ]]; then
  export OPENDAL_MONGODB_KEY_FIELD=record_key
  export OPENDAL_MONGODB_VALUE_FIELD=payload.data
  export OPENDAL_GRIDFS_BUCKET=opendal_bucket
  export OPENDAL_GRIDFS_CHUNK_SIZE=16
else
  export OPENDAL_MONGODB_KEY_FIELD=key
  export OPENDAL_MONGODB_VALUE_FIELD=value
  export OPENDAL_GRIDFS_BUCKET=fs
  export OPENDAL_GRIDFS_CHUNK_SIZE=261120
fi

export OPENDAL_GRIDFS_CONNECTION_STRING="$connection_string"
export OPENDAL_GRIDFS_DATABASE=opendal
export OPENDAL_GRIDFS_ROOT="$run_root"

case "$service" in
  mongodb)
    (cd "$ROOT_DIR" && cargo test -p opendal-service-mongodb --test mongodb -- --ignored --nocapture --test-threads=1)
    ;;
  gridfs)
    (cd "$ROOT_DIR" && cargo test -p opendal-service-gridfs --test gridfs -- --ignored --nocapture --test-threads=1)
    ;;
esac
