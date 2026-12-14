//! Public consumer coverage for typed delivery, Domain binding and Error identity.

use kernel_oss::error::{Classification, Error, Kind, Origin, OriginCode, OriginNamespace};
use kernel_oss::usecase_event_handler::{NoOpUsecaseEventHandler, UsecaseEventHandler};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

struct ReadEvent(u32);
trait ReadHandler: UsecaseEventHandler<Event = ReadEvent> {}
trait AuditHandler: UsecaseEventHandler<Event = ReadEvent> {}
impl ReadHandler for NoOpUsecaseEventHandler<ReadEvent> {}
impl AuditHandler for NoOpUsecaseEventHandler<ReadEvent> {}

struct ReadResponse(String);
trait ResponseHandler: UsecaseEventHandler<Event = ReadResponse> {}
impl ResponseHandler for NoOpUsecaseEventHandler<ReadResponse> {}

struct Output(Mutex<Vec<u32>>);
impl UsecaseEventHandler for Output {
    type Event = ReadEvent;

    fn handle(&self, event: ReadEvent) -> Result<(), Error> {
        self.0
            .lock()
            .map_err(|_| Error::for_system(Kind::FailedPrecondition, "Output lock is poisoned."))?
            .push(event.0);
        Ok(())
    }
}
impl ReadHandler for Output {}

/// A real realization and the Domain-owned no-op binding share one exact seam.
#[test]
fn typed_marker_dispatches_real_and_no_op_handlers_success() {
    let output = Arc::new(Output(Mutex::new(Vec::new())));
    let real: Arc<dyn ReadHandler> = output.clone();
    let no_op: Arc<dyn ReadHandler> = Arc::new(NoOpUsecaseEventHandler::new());
    assert_eq!(real.handle(ReadEvent(7)), Ok(()));
    assert_eq!(no_op.handle(ReadEvent(9)), Ok(()));
    assert_eq!(*output.0.lock().expect("test output lock is healthy"), [7]);
}

/// Two capability markers can share an input without becoming the same trait.
#[test]
fn same_input_supports_distinct_explicit_marker_bindings_success() {
    let read: Arc<dyn ReadHandler> = Arc::new(NoOpUsecaseEventHandler::new());
    let audit: Arc<dyn AuditHandler> = Arc::new(NoOpUsecaseEventHandler::new());
    assert_eq!(read.handle(ReadEvent(1)), Ok(()));
    assert_eq!(audit.handle(ReadEvent(2)), Ok(()));
}

/// Direct-response delivery consumes a non-Clone response without another envelope.
#[test]
fn finalized_response_is_a_valid_exact_input_success() {
    let handler: &dyn ResponseHandler = &NoOpUsecaseEventHandler::new();
    let response = ReadResponse(String::from("bounded response"));
    assert_eq!(response.0, "bounded response");
    assert_eq!(handler.handle(response), Ok(()));
}

/// Safe shared Handlers need not require Send/Sync on their associated input.
#[test]
fn base_supports_non_send_input_with_synchronous_consumption_success() {
    struct LocalInputHandler;
    impl UsecaseEventHandler for LocalInputHandler {
        type Event = Rc<()>;
        fn handle(&self, input: Self::Event) -> Result<(), Error> {
            drop(input);
            Ok(())
        }
    }
    let input = Rc::new(());
    let handler: &dyn UsecaseEventHandler<Event = Rc<()>> = &LocalInputHandler;
    assert_eq!(handler.handle(Rc::clone(&input)), Ok(()));
    assert_eq!(Rc::strong_count(&input), 1);
}

/// Trait-object dispatch preserves the full returned Error, including optional Classification.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Role: test
/// Test size: SM
#[test]
fn delivery_error_preserves_complete_classified_error() {
    struct FailedDelivery(Error);
    impl UsecaseEventHandler for FailedDelivery {
        type Event = ReadEvent;
        fn handle(&self, _: ReadEvent) -> Result<(), Error> {
            Err(self.0.clone())
        }
    }
    impl ReadHandler for FailedDelivery {}

    let classification = Classification::new(
        OriginNamespace::try_new("example", Origin::UsecaseEventHandler("read-handler"))
            .expect("valid synthetic namespace"),
        OriginCode::try_new("delivery_failed").expect("valid synthetic code"),
    );
    let plain = Error::for_system(Kind::FailedPrecondition, "Delivery failed.");
    let attached = plain
        .try_with_attached_classification(classification)
        .expect("classification absent");
    for expected in [plain, attached] {
        let handler: Arc<dyn ReadHandler> = Arc::new(FailedDelivery(expected.clone()));
        assert_eq!(handler.handle(ReadEvent(1)), Err(expected));
    }
}

/// The test-owned handler refuses a poisoned output prerequisite before pushing.
/// Full Result equality covers the exact unclassified Error; the existing vector
/// and poison state remain unchanged. This adds no production Handler policy.
/// Kernel contract: attestify/kernel-oss/docs/error/README.md#verification-boundary
/// Kernel contract revision: sha256:974ce01cdd3ed5715df833ba031e58e706f44d18ba820b49228a33746ad075c4
/// Kernel contract targets: EC-T16
/// Role: test
/// Test size: SM
#[test]
fn poisoned_output_refuses_delivery_error() {
    let output = Arc::new(Output(Mutex::new(vec![7])));
    let poisoning = Arc::clone(&output);
    let worker = std::thread::spawn(move || {
        let _guard = poisoning.0.lock().expect("healthy setup lock");
        panic!("deliberate test-owned lock poisoning");
    });
    assert!(worker.join().is_err());
    let handler: &dyn ReadHandler = output.as_ref();
    assert_eq!(
        handler.handle(ReadEvent(9)),
        Err(Error::for_system(
            Kind::FailedPrecondition,
            "Output lock is poisoned."
        ))
    );
    assert!(output.0.is_poisoned());
    let preserved = output.0.lock().expect_err("poison remains").into_inner();
    assert_eq!(*preserved, [7]);
}
