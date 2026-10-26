//! Verifies the actual New Identity contract through compiler/process boundaries.
//! Blueprint: kernel-new-identity-gw@0.1.0
//! Blueprint type: gateway
//! Role: test
//! Verification targets: NI-T10, NI-T11, NI-T15
//! Layout: NI-F09
//! Test size: MD
//! One bounded compiler suite shares its positive control; each rejection has
//! separate exit/code/obligation assertions. No Kernel replacement is supplied.

use std::fs;
use std::panic::{catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Encodes a path as a TOML basic string, including quotes and control characters.
fn quoted_path(path: &Path) -> String {
    let mut quoted = String::from("\"");
    for character in path
        .to_str()
        .expect("fixture paths must be valid UTF-8")
        .chars()
    {
        match character {
            '\\' => quoted.push_str("\\\\"),
            '"' => quoted.push_str("\\\""),
            c if c.is_control() => quoted.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

/// Runs the current Cargo offline against the isolated workspace and actual library.
fn cargo(workspace: &Path, operation: &str, name: &str) -> Output {
    Command::new(env!("CARGO"))
        .args([operation, "--offline", "--quiet", "--bin", name])
        .arg("--manifest-path")
        .arg(workspace.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(workspace.join("build"))
        .current_dir(workspace)
        .env("CARGO_TERM_COLOR", "never")
        .output()
        .expect("Cargo must run to verify the New Identity compiler boundary")
}

/// Creates deterministic fixture metadata; nested resolution never edits the root lock.
fn prepare_workspace(root: &Path, workspace: &Path, names: &[&str]) {
    fs::create_dir_all(workspace).expect("create isolated New Identity compiler workspace");
    let mut manifest = format!(
        "[workspace]\n[package]\nname = \"new_identity_consumer\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\
         [dependencies]\nkernel_oss = {{ path = {} }}\n",
        quoted_path(root),
    );
    for name in names {
        manifest.push_str(&format!(
            "[[bin]]\nname = \"{name}\"\npath = {}\n",
            quoted_path(
                &root
                    .join("tests/fixtures/new_identity")
                    .join(format!("{name}.rs"))
            )
        ));
    }
    fs::write(workspace.join("Cargo.toml"), manifest)
        .expect("write New Identity fixture manifest pointing to actual library and fixtures");
}

/// Blueprint: kernel-new-identity-gw@0.1.0
/// Blueprint type: gateway
/// Role: test
/// Verification targets: NI-T10, NI-T11, NI-T15
/// Layout: NI-F09
/// Test size: MD
///
/// Positive public construction executes silently before six independent intended
/// compiler rejections. Fixture-level assertions own their additional targets;
/// process success does not establish a production Driver or downstream adoption.
#[test]
fn public_new_identity_compiler_contract_success() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace: PathBuf = root
        .join("target")
        .join(format!("new-identity-contract-{}", std::process::id()));
    if workspace.exists() {
        fs::remove_dir_all(&workspace).expect("remove stale New Identity compiler output");
    }
    // Catch harness assertions only so fixture output is cleaned before failure
    // propagates. The fixture executes in a subprocess; its panic is never caught.
    let outcome = catch_unwind(|| {
        let cases = [
            (
                "response_literal",
                &["E0451"][..],
                &["field `identity`"][..],
            ),
            (
                "response_default",
                &["E0277"][..],
                &["NewIdentityResponse: Default"][..],
            ),
            ("response_mutation", &["E0594"][..], &["cannot assign"][..]),
            (
                "raw_ulid_result",
                &["E0308", "E0271"][..],
                &["mismatched types", "type mismatch resolving"][..],
            ),
            (
                "response_copy",
                &["E0277"][..],
                &["NewIdentityResponse: Copy"][..],
            ),
            (
                "response_hash",
                &["E0277"][..],
                &["NewIdentityResponse: Hash"][..],
            ),
        ];
        let names: Vec<_> = std::iter::once("positive")
            .chain(cases.iter().map(|(name, _, _)| *name))
            .collect();
        prepare_workspace(root, &workspace, &names);
        let positive = cargo(&workspace, "build", "positive");
        assert!(
            positive.status.success(),
            "positive fixture must compile: {}",
            String::from_utf8_lossy(&positive.stderr)
        );
        let run = Command::new(
            workspace
                .join("build/debug")
                .join(format!("positive{}", std::env::consts::EXE_SUFFIX)),
        )
        .output()
        .expect("execute the actual public Response fixture binary");
        assert!(
            run.status.success(),
            "positive Response fixture must return normally: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(
            run.stdout.is_empty(),
            "positive fixture must emit no stdout"
        );
        assert!(
            run.stderr.is_empty(),
            "positive fixture must emit no stderr"
        );
        for (name, error_codes, obligations) in cases {
            let output = cargo(&workspace, "check", name);
            let diagnostic = String::from_utf8_lossy(&output.stderr);
            assert!(!output.status.success(), "{name} unexpectedly compiled");
            let markers: Vec<_> = error_codes
                .iter()
                .map(|code| format!("error[{code}]"))
                .collect();
            for marker in &markers {
                assert!(
                    diagnostic.contains(marker),
                    "{name} must contain {marker}:\n{diagnostic}"
                );
            }
            for obligation in obligations {
                assert!(
                    diagnostic.contains(obligation),
                    "{name} must identify {obligation}:\n{diagnostic}"
                );
            }
            assert!(
                diagnostic
                    .lines()
                    .filter(|line| line.starts_with("error["))
                    .all(|line| markers.iter().any(|marker| line.starts_with(marker))),
                "{name} must not hide an unrelated compiler error:\n{diagnostic}"
            );
        }
    });
    let cleanup = if workspace.exists() {
        fs::remove_dir_all(&workspace)
    } else {
        Ok(())
    };
    if let Err(panic) = outcome {
        if let Err(error) = cleanup {
            eprintln!("New Identity fixture cleanup also failed: {error}");
        }
        resume_unwind(panic);
    }
    cleanup.expect("remove New Identity fixture manifests, lockfile and build output");
}
