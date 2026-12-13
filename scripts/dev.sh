#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
case "${1:-}" in
    run|build|test)
        command_name=$1
        shift
        exec cargo "$command_name" --locked "$@"
        ;;
    web|serve-web|test-web|package)
        exec "${PYTHON:-python3}" scripts/package.py "$@"
        ;;
    *)
        echo "Usage: ./scripts/dev.sh run|build|test [cargo options] | web | serve-web [port] | test-web | package [TARGET...]" >&2
        exit 2
        ;;
esac
