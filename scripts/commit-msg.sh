#!/bin/sh
# SPDX-FileCopyrightText: 2026 Iskaa303
# SPDX-License-Identifier: OSL-3.0
# Enforces the Conventional Commit subject.
set -eu

subject=$(head -n 1 "$1")

case "$subject" in
Merge* | Revert* | fixup!* | squash!*) exit 0 ;;
esac

if ! printf '%s' "$subject" | grep -Eq '^(feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert)(\([a-z0-9._/-]+\))?!?: .+$'; then
	echo "commit-msg: subject must be a Conventional Commit, e.g. 'feat(sim): add the timing wheel'." >&2
	exit 1
fi
