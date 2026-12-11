# SPDX-FileCopyrightText: 2026 Iskaa303
# SPDX-License-Identifier: OSL-3.0

{
  pkgs,
  ...
}:
{
  languages.rust.enable = true;

  packages = with pkgs; [
    actionlint
    cargo-deny
    reuse
    shellcheck
    typos
  ];

  git-hooks.hooks = {
    rustfmt = {
      enable = true;
      entry = "cargo fmt --all --check";
      files = "\\.rs$";
      pass_filenames = false;
    };
    typos = {
      enable = true;
      entry = "typos";
      pass_filenames = false;
    };
    commit-message = {
      enable = true;
      name = "commit message";
      entry = "sh scripts/commit-msg.sh";
      stages = [ "commit-msg" ];
    };
  };

  enterShell = ''
    echo "checks: cargo xtask validate"
  '';
}
