//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Role: test
//! Test size: SM

use crate::error::{Audience, Error, Kind, Origin, OriginNamespace};
use crate::values::Value;

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T01, EC-T03
/// Role: test
/// Test size: SM
#[test]
fn typed_roles_runtime_static_success() {
    let roles = [
        (Origin::Kernel("contract-1"), "kernel"),
        (Origin::KernelValue("contract-1"), "kernel:value"),
        (Origin::KernelGateway("contract-1"), "kernel:gateway"),
        (Origin::KernelUsecase("contract-1"), "kernel:usecase"),
        (Origin::DomainKernel("contract-1"), "domain:kernel"),
        (Origin::Usecase("contract-1"), "domain:usecase"),
        (Origin::Gateway("contract-1"), "domain:gateway"),
        (Origin::Value("contract-1"), "domain:value"),
        (
            Origin::UsecaseEventHandler("contract-1"),
            "domain:event-handler",
        ),
        (Origin::Application("contract-1"), "application"),
        (
            Origin::ApplicationConfiguration("contract-1"),
            "application:configuration",
        ),
        (
            Origin::ApplicationComposition("contract-1"),
            "application:composition",
        ),
        (
            Origin::ApplicationRegistration("contract-1"),
            "application:registration",
        ),
        (
            Origin::ApplicationRuntime("contract-1"),
            "application:runtime",
        ),
        (Origin::GatewayDriver("contract-1"), "gateway:driver"),
        (
            Origin::GatewayDriverConfiguration("contract-1"),
            "gateway:driver:configuration",
        ),
        (Origin::GatewayAdapter("contract-1"), "gateway:adapter"),
        (Origin::GatewayProtocol("contract-1"), "gateway:protocol"),
        (
            Origin::GatewayExtension("contract-1"),
            "domain:gateway:extension",
        ),
        (
            Origin::UsecaseExtension("contract-1"),
            "domain:usecase:extension",
        ),
        (Origin::IoDriver("contract-1"), "io:driver"),
        (Origin::CliDriver("contract-1"), "io:driver:cli"),
        (
            Origin::CliDriverConfiguration("contract-1"),
            "io:driver:cli:configuration",
        ),
        (Origin::CliCommand("contract-1"), "io:driver:cli:command"),
        (Origin::ServerDriver("contract-1"), "io:driver:server"),
        (
            Origin::ServerDriverConfiguration("contract-1"),
            "io:driver:server:configuration",
        ),
        (Origin::ServerRoute("contract-1"), "io:driver:server:route"),
        (
            Origin::CliCommandAdapter("contract-1"),
            "io:driver:cli:command:adapter",
        ),
        (
            Origin::ServerRouteAdapter("contract-1"),
            "io:driver:server:route:adapter",
        ),
        (Origin::IoProtocol("contract-1"), "io:protocol"),
        (Origin::ClientDriver("contract-1"), "client:driver"),
        (
            Origin::ClientConfiguration("contract-1"),
            "client:driver:configuration",
        ),
        (Origin::Datastore("contract-1"), "datastore"),
        (
            Origin::DatastoreConfiguration("contract-1"),
            "datastore:configuration",
        ),
    ];
    for (origin, role) in roles {
        let expected = format!("arn:error:fixed-library:{role}:contract-1");
        let value =
            OriginNamespace::try_new_static("fixed-library", origin).expect("valid static fields");
        assert_eq!(value.as_str(), expected);
    }
    assert_eq!(
        OriginNamespace::try_new("fixed-library", Origin::Kernel(String::from("contract-1")))
            .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::Kernel("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::KernelValue(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::KernelValue("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::KernelGateway(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::KernelGateway("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::KernelUsecase(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::KernelUsecase("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::DomainKernel(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::DomainKernel("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new("fixed-library", Origin::Usecase(String::from("contract-1")))
            .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::Usecase("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new("fixed-library", Origin::Gateway(String::from("contract-1")))
            .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::Gateway("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new("fixed-library", Origin::Value(String::from("contract-1")))
            .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::Value("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::UsecaseEventHandler(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::UsecaseEventHandler("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::Application(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::Application("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::ApplicationConfiguration(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static(
            "fixed-library",
            Origin::ApplicationConfiguration("contract-1")
        )
        .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::ApplicationComposition(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static(
            "fixed-library",
            Origin::ApplicationComposition("contract-1")
        )
        .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::ApplicationRegistration(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static(
            "fixed-library",
            Origin::ApplicationRegistration("contract-1")
        )
        .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::ApplicationRuntime(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::ApplicationRuntime("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::GatewayDriver(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::GatewayDriver("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::GatewayDriverConfiguration(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static(
            "fixed-library",
            Origin::GatewayDriverConfiguration("contract-1")
        )
        .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::GatewayAdapter(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::GatewayAdapter("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::GatewayProtocol(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::GatewayProtocol("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::GatewayExtension(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::GatewayExtension("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::UsecaseExtension(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::UsecaseExtension("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::IoDriver(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::IoDriver("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::CliDriver(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::CliDriver("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::CliDriverConfiguration(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static(
            "fixed-library",
            Origin::CliDriverConfiguration("contract-1")
        )
        .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::CliCommand(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::CliCommand("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::ServerDriver(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::ServerDriver("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::ServerDriverConfiguration(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static(
            "fixed-library",
            Origin::ServerDriverConfiguration("contract-1")
        )
        .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::ServerRoute(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::ServerRoute("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::CliCommandAdapter(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::CliCommandAdapter("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::ServerRouteAdapter(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::ServerRouteAdapter("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::IoProtocol(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::IoProtocol("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::ClientDriver(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::ClientDriver("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::ClientConfiguration(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::ClientConfiguration("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::Datastore(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static("fixed-library", Origin::Datastore("contract-1"))
            .expect("static fields")
    );
    assert_eq!(
        OriginNamespace::try_new(
            "fixed-library",
            Origin::DatastoreConfiguration(String::from("contract-1"))
        )
        .expect("owned fields"),
        OriginNamespace::try_new_static(
            "fixed-library",
            Origin::DatastoreConfiguration("contract-1")
        )
        .expect("static fields")
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T01
/// Role: test
/// Test size: SM
#[test]
fn namespace_slug_constraints_error() {
    for field in [
        "",
        "A",
        "aA",
        "1a",
        "-a",
        "a-",
        "a--b",
        "a_b",
        "a b",
        " a",
        "a\n",
        "é",
        "a/b",
        "a%20",
        "a?b",
        "a#b",
        "find:user",
        "x:realization:y",
        "a:kernel:b",
    ] {
        for (scope, contract) in [(field, "contract"), ("scope", field)] {
            assert_eq!(
                OriginNamespace::try_new(scope, Origin::Gateway(contract)),
                Err(Error::new(
                    Audience::System,
                    Kind::InvalidInput,
                    "Error origin namespace is invalid."
                ))
            );
            assert!(OriginNamespace::try_new_static(scope, Origin::Gateway(contract)).is_none());
        }
    }
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T01, EC-T03
/// Role: test
/// Test size: SM
#[test]
fn namespace_128_byte_boundary_success() {
    let contract = "a".repeat(109);
    let value = OriginNamespace::try_new("a", Origin::Kernel(contract)).expect("128 bytes");
    assert_eq!(value.as_str().len(), 128);
    assert_eq!(
        value.as_str(),
        format!("arn:error:a:kernel:{}", "a".repeat(109))
    );
    assert_eq!(
        OriginNamespace::try_new("a", Origin::Kernel("b"))
            .expect("shortest fields")
            .as_str(),
        "arn:error:a:kernel:b"
    );
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T01
/// Role: test
/// Test size: SM
#[test]
fn namespace_129_byte_boundary_error() {
    assert_eq!(
        OriginNamespace::try_new("a", Origin::Kernel("a".repeat(110))),
        Err(Error::for_system(
            Kind::InvalidInput,
            "Error origin namespace is invalid."
        ))
    );
    assert!(OriginNamespace::try_new_static("a", Origin::Kernel("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")).is_none());
}

/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T03
/// Role: test
/// Test size: SM
#[test]
fn namespace_value_and_formatting_success() {
    let values = [
        OriginNamespace::try_new("scope", Origin::Gateway("contract")).expect("runtime"),
        OriginNamespace::try_new_static("scope", Origin::Gateway("contract")).expect("static"),
        OriginNamespace::try_new("a", Origin::Kernel("a".repeat(109))).expect("boundary"),
    ];
    for value in values {
        let before = value.clone();
        assert_eq!(value.value(), value.as_str());
        assert_eq!(format!("{value}"), value.as_str());
        assert_eq!(value.to_string(), value.as_str());
        assert_eq!(value, before);
    }
}
