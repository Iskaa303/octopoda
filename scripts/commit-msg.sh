#!/bin/sh
# SPDX-FileCopyrightText: 2026 Iskaa303
# SPDX-License-Identifier: OSL-3.0
# Enforces the Conventional Commit subject and the 0rwx AI disclosure.
set -eu

subject=$(head -n 1 "$1")

case "$subject" in
Merge* | Revert* | fixup!* | squash!*) exit 0 ;;
esac

if ! printf '%s' "$subject" | grep -Eq '^(feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert)(\([a-z0-9._/-]+\))?!?: .+$'; then
	echo "commit-msg: subject must be a Conventional Commit, e.g. 'feat(sim): add the timing wheel'." >&2
	exit 1
fi

if ! grep -Eq '^0rwx: (ZER0|READ|WRITE|EXECUTE)( |$)' "$1"; then
	cat >&2 <<'TEXT'
commit-msg: add an AI disclosure trailer:

  0rwx: ZER0      no model read or wrote this
  0rwx: READ      a model read it, you wrote it
  0rwx: WRITE     a model wrote it, you reviewed it
  0rwx: EXECUTE   generated and mostly unread

Run `git commit -e` and add the line, or `git commit --amend`.
TEXT
	exit 1
fi
