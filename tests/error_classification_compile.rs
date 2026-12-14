//! Compiler controls use the actual Kernel crate and independent fixture roots.
//! Each negative builds and silently runs the positive first. No replacement SDK,
//! dependencies, shared negative file, or compiler failure due to setup is credited.

use std::fs;
use std::panic::{catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Encodes actual paths, including spaces and control characters, as TOML strings.
fn quoted_path(path: &Path) -> String {
    let mut quoted = String::from("\"");
    for character in path.to_str().expect("fixture paths are UTF-8").chars() {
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

/// Runs the installed current Cargo against only this isolated offline workspace.
fn cargo(workspace: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO"))
        .args(args)
        .arg("--offline")
        .arg("--manifest-path")
        .arg(workspace.join("Cargo.toml"))
        .current_dir(workspace)
        .env("CARGO_TARGET_DIR", workspace.join("build"))
        .env("CARGO_TERM_COLOR", "never")
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .expect("installed Cargo must execute the actual compiler fixture")
}

/// Each independently named test has its own process/case workspace and lockfile.
fn prepare(root: &Path, workspace: &Path, negative: Option<&str>) {
    fs::create_dir_all(workspace).expect("create isolated compiler workspace");
    let mut manifest = format!(
        "[workspace]\n[package]\nname = \"error_classification_consumer\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[dependencies]\nkernel_oss = {{ path = {} }}\n",
        quoted_path(root)
    );
    for name in std::iter::once("positive").chain(negative) {
        manifest.push_str(&format!(
            "[[bin]]\nname = \"{name}\"\npath = {}\n",
            quoted_path(
                &root
                    .join("tests/fixtures/error_classification")
                    .join(format!("{name}.rs"))
            )
        ));
    }
    fs::write(workspace.join("Cargo.toml"), manifest)
        .expect("write actual-library fixture manifest");
    let lock = cargo(workspace, &["generate-lockfile"]);
    assert!(
        lock.status.success(),
        "isolated resolution failed: {}",
        String::from_utf8_lossy(&lock.stderr)
    );
}

/// Build and direct execution prove the real positive before any intended rejection.
fn positive(workspace: &Path) {
    let build = cargo(
        workspace,
        &["build", "--locked", "--quiet", "--bin", "positive"],
    );
    assert!(
        build.status.success(),
        "positive compilation failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(
        workspace
            .join("build/debug")
            .join(format!("positive{}", std::env::consts::EXE_SUFFIX)),
    )
    .output()
    .expect("execute real positive binary");
    assert!(
        run.status.success(),
        "positive execution failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(run.stdout.is_empty(), "positive binary emitted stdout");
    assert!(run.stderr.is_empty(), "positive binary emitted stderr");
}

/// Removes generated case output, retrying only a transient directory-not-empty
/// race on filesystems that create metadata during removal. Errors remain failures.
fn cleanup_workspace(workspace: &Path) -> std::io::Result<()> {
    for attempt in 0..5 {
        match fs::remove_dir_all(workspace) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::DirectoryNotEmpty && attempt < 4 => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(error) => return Err(error),
        }
    }
    unreachable!("bounded cleanup loop always returns")
}

/// Shared mechanics preserve separate positive/negative evidence for every test.
fn verify(name: Option<&str>, expected_code: &str, obligation: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let parent = root.join("target").join(format!(
        "error-classification-contract-{}",
        std::process::id()
    ));
    let workspace: PathBuf = parent.join(name.unwrap_or("positive"));
    if workspace.exists() {
        cleanup_workspace(&workspace).expect("remove stale fixture output");
    }
    let root_lock =
        fs::read(root.join("Cargo.lock")).expect("read root lock before isolated resolution");
    let outcome = catch_unwind(|| {
        prepare(root, &workspace, name);
        positive(&workspace);
        // --nocapture retains exact generated input/lock evidence before cleanup.
        println!(
            "case={}\nmanifest:\n{}\nlock:\n{}",
            name.unwrap_or("positive"),
            fs::read_to_string(workspace.join("Cargo.toml")).expect("read generated manifest"),
            fs::read_to_string(workspace.join("Cargo.lock")).expect("read resolved fixture lock")
        );
        if let Some(name) = name {
            let output = cargo(&workspace, &["check", "--locked", "--quiet", "--bin", name]);
            let diagnostic = String::from_utf8_lossy(&output.stderr);
            assert!(!output.status.success(), "{name} unexpectedly compiled");
            let marker = format!("error[{expected_code}]");
            assert!(
                diagnostic.contains(&marker),
                "{name} must fail with {marker}:\n{diagnostic}"
            );
            assert!(
                diagnostic.contains(obligation),
                "{name} must identify {obligation}:\n{diagnostic}"
            );
            assert!(
                diagnostic
                    .lines()
                    .filter(|line| line.starts_with("error["))
                    .all(|line| line.starts_with(&marker)),
                "{name} must not hide another diagnostic: \n{diagnostic}"
            );
            println!("case={name} expected rejection {expected_code}:\n{diagnostic}");
        }
        assert_eq!(
            fs::read(root.join("Cargo.lock")).expect("read root lock after fixture"),
            root_lock,
            "isolated consumer must not alter root resolution"
        );
    });
    let cleanup = if workspace.exists() {
        cleanup_workspace(&workspace)
    } else {
        Ok(())
    };
    if let Err(panic) = outcome {
        if let Err(error) = cleanup {
            eprintln!("fixture cleanup also failed: {error}");
        }
        let _ = fs::remove_dir(&parent);
        resume_unwind(panic);
    }
    cleanup.expect("remove case manifests, lock and compiler outputs");
    // Concurrent siblings may still own the parent; the last one removes it.
    if let Err(error) = fs::remove_dir(parent) {
        assert!(
            matches!(
                error.kind(),
                std::io::ErrorKind::DirectoryNotEmpty | std::io::ErrorKind::NotFound
            ),
            "remove empty fixture parent: {error}"
        );
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17,EC-T18
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F044 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Compile and run its actual positive source with exit 0 and empty stdout/stderr.
#[test]
fn positive_positive_success() {
    verify(None, "", "");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F045 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_invalid_namespace_const_success() {
    verify(
        Some("invalid_namespace_const"),
        "E0080",
        "namespace must be valid",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F046 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_invalid_code_const_success() {
    verify(Some("invalid_code_const"), "E0080", "code must be valid");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F047 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_namespace_too_long_const_success() {
    verify(
        Some("namespace_too_long_const"),
        "E0080",
        "namespace must be valid",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F048 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_code_too_long_const_success() {
    verify(Some("code_too_long_const"), "E0080", "code must be valid");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F049 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_non_static_namespace_success() {
    verify(
        Some("non_static_namespace"),
        "E0597",
        "does not live long enough",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F050 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_non_static_code_success() {
    verify(
        Some("non_static_code"),
        "E0597",
        "does not live long enough",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F051 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_not_definition_success() {
    verify(Some("not_definition"), "E0277", "ErrorDefinition");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F052 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_missing_definition_method_success() {
    verify(
        Some("missing_definition_method"),
        "E0046",
        "missing: `error`",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F053 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_wrong_definition_return_success() {
    verify(
        Some("wrong_definition_return"),
        "E0053",
        "expected `Classification`",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F054 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_removed_root_descriptor_success() {
    verify(
        Some("removed_root_descriptor"),
        "E0432",
        "ErrorProvenanceDescriptor",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F055 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_removed_nested_descriptor_success() {
    verify(
        Some("removed_nested_descriptor"),
        "E0432",
        "could not find `provenance`",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F056 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_removed_root_version_success() {
    verify(
        Some("removed_root_version"),
        "E0432",
        "ErrorProvenanceSchemaVersion",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F057 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_removed_nested_version_success() {
    verify(
        Some("removed_nested_version"),
        "E0432",
        "could not find `provenance`",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F058 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_removed_root_container_success() {
    verify(Some("removed_root_container"), "E0432", "ErrorProvenance");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F059 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_removed_nested_container_success() {
    verify(
        Some("removed_nested_container"),
        "E0432",
        "could not find `provenance`",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F060 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_removed_provenance_accessor_success() {
    verify(Some("removed_provenance_accessor"), "E0599", "provenance");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F061 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_removed_has_current_success() {
    verify(
        Some("removed_has_current"),
        "E0599",
        "has_current_provenance",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F062 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_removed_attach_success() {
    verify(
        Some("removed_attach"),
        "E0599",
        "try_with_attached_provenance",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F063 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_removed_derive_success() {
    verify(
        Some("removed_derive"),
        "E0599",
        "try_with_derived_provenance",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F064 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_removed_clear_success() {
    verify(Some("removed_clear"), "E0599", "without_provenance");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F065 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_removed_schema_accessor_success() {
    verify(Some("removed_schema_accessor"), "E0599", "schema_version");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T15,EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F066 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_classification_arity_success() {
    verify(Some("classification_arity"), "E0061", "3 arguments");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F067 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_classification_literal_success() {
    verify(Some("classification_literal"), "E0451", "private");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F068 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_classification_mutation_success() {
    verify(Some("classification_mutation"), "E0594", "cannot assign");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F069 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_classification_default_success() {
    verify(
        Some("classification_default"),
        "E0277",
        "Classification: Default",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F070 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_error_default_success() {
    verify(
        Some("error_default"),
        "E0277",
        "kernel_oss::error::Error: Default",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// One independently named parent harness #[test] owns EC-OSS-F071 execution only; child API/validator targets remain at that real fixture, combined by Implementation Review. Build and silently run the correct real positive first, then compile this root separately; check the manifest diagnostic and obligation. Clean isolated workspace on success and panic.
#[test]
fn rejects_error_hash_success() {
    verify(
        Some("error_hash"),
        "E0277",
        "kernel_oss::error::Error: Hash",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// Executes the separate removed_error_origin_namespace root after its own actual positive control.
#[test]
fn rejects_removed_error_origin_namespace_success() {
    verify(
        Some("removed_error_origin_namespace"),
        "E0432",
        "ErrorOriginNamespace",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// Executes the separate removed_error_origin_code root after its own actual positive control.
#[test]
fn rejects_removed_error_origin_code_success() {
    verify(
        Some("removed_error_origin_code"),
        "E0432",
        "ErrorOriginCode",
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// Executes the separate raw_namespace_constructor root after its own actual positive control.
#[test]
fn rejects_raw_namespace_constructor_success() {
    verify(Some("raw_namespace_constructor"), "E0061", "Origin");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// Executes the separate raw_static_namespace_constructor root after its own actual positive control.
#[test]
fn rejects_raw_static_namespace_constructor_success() {
    verify(Some("raw_static_namespace_constructor"), "E0061", "Origin");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// Executes the separate raw_builder_namespace root after its own actual positive control.
#[test]
fn rejects_raw_builder_namespace_success() {
    verify(Some("raw_builder_namespace"), "E0308", "OriginNamespace");
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T17
/// Role: test
/// Test size: MD
/// Executes the separate reserved_gateway_event_handler root after its own actual positive control.
#[test]
fn rejects_reserved_gateway_event_handler_success() {
    verify(
        Some("reserved_gateway_event_handler"),
        "E0599",
        "GatewayEventHandler",
    );
}
