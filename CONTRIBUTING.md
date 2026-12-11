<!-- SPDX-FileCopyrightText: 2026 Iskaa303 -->
<!-- SPDX-License-Identifier: OSL-3.0 -->

# Contributing

## Changes

Open an issue first, unless it is a typo. Branch from `dev` as `<type>/<slug>`, send a pull
request into `dev`, it lands as one squash commit. `main` only holds releases.

`cargo xtask validate` must pass. `devenv shell` provides the toolchain and installs the commit
hooks.

Sign off every commit (`git commit -s`), the project uses the DCO and no CLA. Every new file
starts with the two SPDX tags.

## Commits

```
<type>(<scope>): <subject>
```

Imperative, lower case, no trailing period. `!` before the colon marks a breaking change. Types:
`feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore`, `revert`. Scope is the
crate name without the `octopoda-` prefix. `CHANGELOG.md` is generated from these subjects.

The last line discloses what a model was allowed to do, using [0rwx](https://0rwx.com/):

```
0rwx: ZER0     no model read or wrote this
0rwx: READ     a model read it, you wrote it
0rwx: WRITE    a model wrote it, you reviewed it
0rwx: EXECUTE  generated, not read line by line
```

A pull request carries the same line at the top of its body. Automated commits are exempt.

## Rules

- No panics in library code: `unwrap`, `expect` and `panic!` are denied.
- `unsafe` is denied.
- `octopoda-core` and `octopoda-nn` build without `std`.
- No floating point in the per-tick path.
- Same seed and input give the same raster. Unordered iteration is a bug.
- Comments state constraints the code cannot show. New behaviour ships with a test.

## Checks

`cargo xtask validate` runs rustfmt, clippy, tests, rustdoc, the `no_std` build, cargo-deny and
typos. CI repeats it and adds reuse, actionlint and the commit rules. The hooks come from
`devenv.nix`; CI with protected `dev` and `main` is the real gate, since `.git/hooks` is local.

## Git

Object IDs are SHA-256, 64 hex characters, chosen at repository creation and unchangeable. Git
2.30 or later. libgit2 cannot read the repository, so tools built on it, `cargo-release` and
`release-plz` included, do not work here.

## Versioning

0.0.x, no compatibility promise, MSRV 1.85. Prereleases run `0.0.1-alpha.N`, `-beta.N`, `-rc.N`,
then `0.0.1`. `prealpha`, `dev` and `release` are not used because they sort after `beta` and
`rc`.

To release: set `version` in the root `Cargo.toml` on `dev`, merge into `main`, tag
`v0.0.1-alpha.1` and push the tag. The tag builds, publishes to crates.io and opens the release;
a `-` in the tag makes it a prerelease. docs.rs follows the publish.

## Licence

OSL-3.0. GPL, AGPL and SSPL code cannot be absorbed.
