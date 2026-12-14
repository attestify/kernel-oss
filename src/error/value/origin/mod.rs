//! Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
//! Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
//! Kernel contract targets: EC-T01, EC-T12
//! Role: implementation

#[cfg(test)]
mod tests;

/// Closed role and contract input. Validation belongs to [`crate::error::OriginNamespace`].
///
/// This input carries no scope, history or occurrence data. GatewayEventHandler
/// remains reserved and has no callable variant.
pub enum Origin<T> {
    /// Selects the `kernel` semantic-owner role.
    Kernel(T),
    /// Selects the `kernel:value` semantic-owner role.
    KernelValue(T),
    /// Selects the `kernel:gateway` semantic-owner role.
    KernelGateway(T),
    /// Selects the `kernel:usecase` semantic-owner role.
    KernelUsecase(T),
    /// Selects the `domain:kernel` semantic-owner role.
    DomainKernel(T),
    /// Selects the `domain:usecase` semantic-owner role.
    Usecase(T),
    /// Selects the `domain:gateway` semantic-owner role.
    Gateway(T),
    /// Selects the `domain:value` semantic-owner role.
    Value(T),
    /// Selects the `domain:event-handler` semantic-owner role.
    UsecaseEventHandler(T),
    /// Selects the `application` semantic-owner role.
    Application(T),
    /// Selects the `application:configuration` semantic-owner role.
    ApplicationConfiguration(T),
    /// Selects the `application:composition` semantic-owner role.
    ApplicationComposition(T),
    /// Selects the `application:registration` semantic-owner role.
    ApplicationRegistration(T),
    /// Selects the `application:runtime` semantic-owner role.
    ApplicationRuntime(T),
    /// Selects the `gateway:driver` semantic-owner role.
    GatewayDriver(T),
    /// Selects the `gateway:driver:configuration` semantic-owner role.
    GatewayDriverConfiguration(T),
    /// Selects the `gateway:adapter` semantic-owner role.
    GatewayAdapter(T),
    /// Selects the `gateway:protocol` semantic-owner role.
    GatewayProtocol(T),
    /// Selects the `domain:gateway:extension` semantic-owner role.
    GatewayExtension(T),
    /// Selects the `domain:usecase:extension` semantic-owner role.
    UsecaseExtension(T),
    /// Selects the `io:driver` semantic-owner role.
    IoDriver(T),
    /// Selects the `io:driver:cli` semantic-owner role.
    CliDriver(T),
    /// Selects the `io:driver:cli:configuration` semantic-owner role.
    CliDriverConfiguration(T),
    /// Selects the `io:driver:cli:command` semantic-owner role.
    CliCommand(T),
    /// Selects the `io:driver:server` semantic-owner role.
    ServerDriver(T),
    /// Selects the `io:driver:server:configuration` semantic-owner role.
    ServerDriverConfiguration(T),
    /// Selects the `io:driver:server:route` semantic-owner role.
    ServerRoute(T),
    /// Selects the `io:driver:cli:command:adapter` semantic-owner role.
    CliCommandAdapter(T),
    /// Selects the `io:driver:server:route:adapter` semantic-owner role.
    ServerRouteAdapter(T),
    /// Selects the `io:protocol` semantic-owner role.
    IoProtocol(T),
    /// Selects the `client:driver` semantic-owner role.
    ClientDriver(T),
    /// Selects the `client:driver:configuration` semantic-owner role.
    ClientConfiguration(T),
    /// Selects the `datastore` semantic-owner role.
    Datastore(T),
    /// Selects the `datastore:configuration` semantic-owner role.
    DatastoreConfiguration(T),
}

impl<T> Origin<T> {
    /// Borrows the one closed role mapping and its unvalidated contract input.
    pub(in crate::error) const fn parts(&self) -> (&'static str, &T) {
        match self {
            Self::Kernel(contract) => ("kernel", contract),
            Self::KernelValue(contract) => ("kernel:value", contract),
            Self::KernelGateway(contract) => ("kernel:gateway", contract),
            Self::KernelUsecase(contract) => ("kernel:usecase", contract),
            Self::DomainKernel(contract) => ("domain:kernel", contract),
            Self::Usecase(contract) => ("domain:usecase", contract),
            Self::Gateway(contract) => ("domain:gateway", contract),
            Self::Value(contract) => ("domain:value", contract),
            Self::UsecaseEventHandler(contract) => ("domain:event-handler", contract),
            Self::Application(contract) => ("application", contract),
            Self::ApplicationConfiguration(contract) => ("application:configuration", contract),
            Self::ApplicationComposition(contract) => ("application:composition", contract),
            Self::ApplicationRegistration(contract) => ("application:registration", contract),
            Self::ApplicationRuntime(contract) => ("application:runtime", contract),
            Self::GatewayDriver(contract) => ("gateway:driver", contract),
            Self::GatewayDriverConfiguration(contract) => {
                ("gateway:driver:configuration", contract)
            }
            Self::GatewayAdapter(contract) => ("gateway:adapter", contract),
            Self::GatewayProtocol(contract) => ("gateway:protocol", contract),
            Self::GatewayExtension(contract) => ("domain:gateway:extension", contract),
            Self::UsecaseExtension(contract) => ("domain:usecase:extension", contract),
            Self::IoDriver(contract) => ("io:driver", contract),
            Self::CliDriver(contract) => ("io:driver:cli", contract),
            Self::CliDriverConfiguration(contract) => ("io:driver:cli:configuration", contract),
            Self::CliCommand(contract) => ("io:driver:cli:command", contract),
            Self::ServerDriver(contract) => ("io:driver:server", contract),
            Self::ServerDriverConfiguration(contract) => {
                ("io:driver:server:configuration", contract)
            }
            Self::ServerRoute(contract) => ("io:driver:server:route", contract),
            Self::CliCommandAdapter(contract) => ("io:driver:cli:command:adapter", contract),
            Self::ServerRouteAdapter(contract) => ("io:driver:server:route:adapter", contract),
            Self::IoProtocol(contract) => ("io:protocol", contract),
            Self::ClientDriver(contract) => ("client:driver", contract),
            Self::ClientConfiguration(contract) => ("client:driver:configuration", contract),
            Self::Datastore(contract) => ("datastore", contract),
            Self::DatastoreConfiguration(contract) => ("datastore:configuration", contract),
        }
    }
}

impl<T: Into<String>> Origin<T> {
    /// Consumes the supplied contract once; no additional input traits are needed.
    pub(in crate::error) fn into_parts(self) -> (&'static str, String) {
        let role = self.parts().0;
        let contract = match self {
            Self::Kernel(contract)
            | Self::KernelValue(contract)
            | Self::KernelGateway(contract)
            | Self::KernelUsecase(contract)
            | Self::DomainKernel(contract)
            | Self::Usecase(contract)
            | Self::Gateway(contract)
            | Self::Value(contract)
            | Self::UsecaseEventHandler(contract)
            | Self::Application(contract)
            | Self::ApplicationConfiguration(contract)
            | Self::ApplicationComposition(contract)
            | Self::ApplicationRegistration(contract)
            | Self::ApplicationRuntime(contract)
            | Self::GatewayDriver(contract)
            | Self::GatewayDriverConfiguration(contract)
            | Self::GatewayAdapter(contract)
            | Self::GatewayProtocol(contract)
            | Self::GatewayExtension(contract)
            | Self::UsecaseExtension(contract)
            | Self::IoDriver(contract)
            | Self::CliDriver(contract)
            | Self::CliDriverConfiguration(contract)
            | Self::CliCommand(contract)
            | Self::ServerDriver(contract)
            | Self::ServerDriverConfiguration(contract)
            | Self::ServerRoute(contract)
            | Self::CliCommandAdapter(contract)
            | Self::ServerRouteAdapter(contract)
            | Self::IoProtocol(contract)
            | Self::ClientDriver(contract)
            | Self::ClientConfiguration(contract)
            | Self::Datastore(contract)
            | Self::DatastoreConfiguration(contract) => contract.into(),
        };
        (role, contract)
    }
}
