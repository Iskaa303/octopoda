// SPDX-FileCopyrightText: 2026 Iskaa303
// SPDX-License-Identifier: OSL-3.0

//! Repository automation. Run as `cargo xtask <task>`, or `cargo validate`.

mod changelog;

use std::{
    env,
    process::{Command, ExitCode},
};

struct Step {
    name: &'static str,
    program: &'static str,
    args: &'static [&'static str],
    envs: &'static [(&'static str, &'static str)],
}

const STEPS: &[Step] = &[
    Step {
        name: "fmt",
        program: "cargo",
        args: &["fmt", "--all", "--check"],
        envs: &[],
    },
    Step {
        name: "clippy",
        program: "cargo",
        args: &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--",
            "-D",
            "warnings",
        ],
        envs: &[],
    },
    Step {
        name: "test",
        program: "cargo",
        args: &["test", "--workspace", "--all-features"],
        envs: &[],
    },
    Step {
        name: "doc",
        program: "cargo",
        args: &["doc", "--workspace", "--all-features", "--no-deps"],
        envs: &[("RUSTDOCFLAGS", "-D warnings")],
    },
    Step {
        name: "no-std",
        program: "cargo",
        args: &[
            "build",
            "-p",
            "octopoda-core",
            "-p",
            "octopoda-nn",
            "--no-default-features",
            "--features",
            "alloc",
        ],
        envs: &[],
    },
    Step {
        name: "deny",
        program: "cargo",
        args: &["deny", "check"],
        envs: &[],
    },
    Step {
        name: "typos",
        program: "typos",
        args: &["."],
        envs: &[],
    },
];

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let task = args.next().unwrap_or_else(|| "validate".to_owned());
    let rest: Vec<String> = args.collect();
    let ok = match task.as_str() {
        "validate" => validate(),
        "fmt" => run("cargo", &["fmt", "--all"], &[]),
        "changelog" => changelog::write(&rest),
        "notes" => changelog::notes(&rest),
        // REUSE walks every file it can see, so it needs a checkout: build output and the
        // devenv state would otherwise count as untagged sources.
        "licenses" => run("reuse", &["lint"], &[]),
        "doc" => run(
            "cargo",
            &[
                "doc",
                "--workspace",
                "--all-features",
                "--no-deps",
                "--open",
            ],
            &[],
        ),
        other => {
            eprintln!("unknown task `{other}`: validate, fmt, doc, licenses, changelog, notes");
            false
        }
    };
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn validate() -> bool {
    for step in STEPS {
        println!("== {} ({})", step.name, step.program);
        if !run(step.program, step.args, step.envs) {
            println!("== {} failed", step.name);
            return false;
        }
    }
    println!("== all checks passed");
    true
}

fn run(program: &str, args: &[&str], envs: &[(&str, &str)]) -> bool {
    let mut command = Command::new(program);
    command.args(args);
    for (key, value) in envs {
        command.env(key, value);
    }
    match command.status() {
        Ok(status) => status.success(),
        Err(error) => {
            eprintln!("cannot run `{program}`: {error}");
            false
        }
    }
}
