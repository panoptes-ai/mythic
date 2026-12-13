// SPDX-FileCopyrightText: 2026 Panoptes Research, Inc.
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under AGPL-3.0 Section 7 apply; see TRADEMARKS.md at the root of this repository.

use std::{
    cell::Cell,
    num::NonZeroU64,
    pin::{Pin, pin},
    rc::Rc,
    task::{Context, Poll, Waker},
};

use mythic_credentials::{
    Access, Adapter, Broker, CredentialRef, Diagnostic, Exchange, Isolation, Login, Observation,
    Policy, Preview, ProviderLogin, Purpose, Record, Rejection,
};

const CANARY: &str = "synthetic-private-marker";
const AUTH: Purpose = Purpose::Authenticate;

fn number(n: u64) -> NonZeroU64 {
    NonZeroU64::new(n).unwrap()
}

fn exchange(n: u64) -> Exchange {
    Exchange { id: number(n) }
}

// The trusted test host supplies decisions. No test enables a native profile.
struct Host {
    current: Result<Isolation, Rejection>,
    last: Option<Access>,
}

impl Policy for Host {
    fn resolve(&mut self, access: Access) -> Result<Isolation, Rejection> {
        self.last = Some(access);
        self.current
    }
}

// External provider state outlives the disposable Mythic connection.
struct Store {
    credential: &'static str,
    status: Cell<Login>,
    calls: Cell<usize>,
    last: Cell<Option<Access>>,
}

struct FakeLogin(Rc<Store>);

impl ProviderLogin for FakeLogin {
    type Response = Reply;

    fn begin(&mut self, access: Access) -> Reply {
        let store = &self.0;
        store.calls.set(store.calls.get() + 1);
        store.last.set(Some(access));
        let login = match store.status.get() {
            Login::Authenticated if store.credential != CANARY => Login::SignedOut,
            status => status,
        };
        Reply {
            login,
            waited: false,
        }
    }
}

// Deterministic wait boundary. No credential or backend handle crosses it.
struct Reply {
    login: Login,
    waited: bool,
}

impl Future for Reply {
    type Output = Login;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Login> {
        if self.waited {
            return Poll::Ready(self.login);
        }
        self.waited = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

fn receive(
    response: impl Future<Output = Observation>,
    while_pending: impl FnOnce(),
) -> Observation {
    let mut response = pin!(response);
    let mut cx = Context::from_waker(Waker::noop());
    assert!(response.as_mut().poll(&mut cx).is_pending());
    while_pending();
    let Poll::Ready(reply) = response.poll(&mut cx) else {
        panic!("test provider must resolve on the second poll");
    };
    reply
}

struct TestAdapter {
    caller: Adapter,
    broker: Broker<Host, FakeLogin>,
    reference: CredentialRef,
    store: Rc<Store>,
}

impl TestAdapter {
    fn new(id: u64) -> Self {
        Self::with_purpose(id, AUTH)
    }

    fn with_purpose(id: u64, purpose: Purpose) -> Self {
        let caller = Adapter::default();
        let host = Host {
            current: Ok(Isolation::Enforced(number(1))),
            last: None,
        };
        let store = Rc::new(Store {
            credential: CANARY,
            status: Cell::new(Login::Authenticated),
            calls: Cell::new(0),
            last: Cell::new(None),
        });
        let (broker, reference) = Broker::connect(
            &caller,
            number(id),
            purpose,
            host,
            FakeLogin(Rc::clone(&store)),
        );
        Self {
            caller,
            broker,
            reference,
            store,
        }
    }

    fn host(&mut self) -> &mut Host {
        self.broker.policy_mut().unwrap()
    }

    fn preview(&mut self, n: u64) -> Result<Preview, Rejection> {
        self.broker
            .preview(&self.caller, &self.reference, AUTH, exchange(n))
    }

    fn authenticate(&mut self, n: u64) -> Result<Record, Rejection> {
        let work = self.preview(n)?;
        let response = self.broker.start(&self.caller, work)?;
        self.broker.finish(receive(response, || {}))
    }
}

#[test]
fn authorized_adapter_uses_only_the_resolved_exchange() {
    let mut a = TestAdapter::new(7);
    let record = a.authenticate(1).unwrap();
    let access = Access {
        exchange: exchange(1),
        reference: number(7),
        purpose: AUTH,
    };
    assert_eq!(a.host().last, Some(access));
    assert_eq!(a.store.last.get(), Some(access));
    assert_eq!(record.reference(), a.reference.id());
    assert_eq!(record.login(), Login::Authenticated);
}

#[test]
fn another_adapter_cannot_use_a_reference_or_queued_preview() {
    let mut a = TestAdapter::new(7);
    let mut b = TestAdapter::new(8);
    assert!(matches!(
        a.broker.preview(&b.caller, &a.reference, AUTH, exchange(1)),
        Err(Rejection::OutsideGrant)
    ));
    let queued = a.preview(1).unwrap();
    assert!(matches!(
        a.broker.start(&b.caller, queued),
        Err(Rejection::OutsideGrant)
    ));
    assert_eq!(a.store.calls.get(), 0);
    assert_eq!(b.authenticate(1).unwrap().reference(), number(8));
}

#[test]
fn equal_public_labels_cannot_substitute_live_references() {
    let mut a = TestAdapter::new(7);
    let mut b = TestAdapter::new(7);
    assert!(matches!(
        a.broker.preview(&a.caller, &b.reference, AUTH, exchange(1)),
        Err(Rejection::WrongReference)
    ));
    let queued = b.preview(1).unwrap();
    assert!(matches!(
        a.broker.start(&a.caller, queued),
        Err(Rejection::WrongReference)
    ));
    assert_eq!(a.store.calls.get(), 0);
}

#[test]
fn changing_purpose_is_denied_before_provider_contact() {
    let mut a = TestAdapter::new(7);
    assert!(matches!(
        a.broker
            .preview(&a.caller, &a.reference, Purpose::CheckLogin, exchange(1)),
        Err(Rejection::OutsideGrant)
    ));
    assert_eq!(a.store.calls.get(), 0);
}

#[test]
fn secret_use_outside_the_read_graph_grant_never_reaches_the_store() {
    let mut a = TestAdapter::new(7);
    // SEC-01 secret-use resolves revision 1, which excludes use-signer.
    a.host().current = Err(Rejection::OutsideGrant);
    assert_eq!(a.authenticate(1).unwrap_err().to_string(), "outside-grant");
    assert_eq!(a.store.calls.get(), 0);
}

#[test]
fn queued_work_requires_current_authority_and_verified_isolation() {
    for (decision, expected) in [
        (Err(Rejection::Revoked), Rejection::Revoked),
        (
            Err(Rejection::UnresolvedAuthority),
            Rejection::UnresolvedAuthority,
        ),
        (Ok(Isolation::Unproven), Rejection::InsufficientEnforcement),
        (Err(Rejection::OutsideProject), Rejection::OutsideProject),
        (Ok(Isolation::Enforced(number(2))), Rejection::Stale),
    ] {
        let mut a = TestAdapter::new(7);
        let work = a.preview(1).unwrap();
        a.host().current = decision;
        assert_eq!(a.broker.start(&a.caller, work).err(), Some(expected));
        assert_eq!(a.store.calls.get(), 0);
    }
}

#[test]
fn unproven_isolation_prevents_even_a_login_check() {
    let mut a = TestAdapter::with_purpose(7, Purpose::CheckLogin);
    a.host().current = Ok(Isolation::Unproven);
    assert!(matches!(
        a.broker
            .preview(&a.caller, &a.reference, Purpose::CheckLogin, exchange(1)),
        Err(Rejection::InsufficientEnforcement)
    ));
    assert_eq!(a.store.calls.get(), 0);
}

#[test]
fn revoked_authority_suppresses_a_pending_success() {
    let mut a = TestAdapter::new(7);
    let work = a.preview(1).unwrap();
    let response = a.broker.start(&a.caller, work).unwrap();
    let reply = receive(response, || a.host().current = Err(Rejection::Revoked));
    assert_eq!(a.broker.finish(reply), Err(Rejection::Revoked));
    assert_eq!(a.store.calls.get(), 1);
}

#[test]
fn removal_drops_the_binding_but_leaves_provider_sign_in_alone() {
    let mut a = TestAdapter::new(7);
    let work = a.preview(1).unwrap();
    let queued = a.preview(2).unwrap();
    let response = a.broker.start(&a.caller, work).unwrap();
    let reply = receive(response, || assert!(a.broker.disconnect()));
    assert_eq!(Rc::strong_count(&a.store), 1);
    assert!(a.broker.policy_mut().is_none());
    assert_eq!(a.store.status.get(), Login::Authenticated);
    assert!(!a.broker.disconnect());
    assert_eq!(a.broker.finish(reply), Err(Rejection::Revoked));
    assert!(matches!(
        a.broker.start(&a.caller, queued),
        Err(Rejection::Revoked)
    ));
    assert_eq!(a.authenticate(3), Err(Rejection::Revoked));
    assert_eq!(a.store.calls.get(), 1);
}

#[test]
fn old_reply_cannot_complete_a_new_connection_with_the_same_label() {
    let mut a = TestAdapter::new(7);
    let work = a.preview(1).unwrap();
    let response = a.broker.start(&a.caller, work).unwrap();
    let reply = receive(response, || assert!(a.broker.disconnect()));
    let mut replacement = TestAdapter::new(7);
    replacement.store.status.set(Login::SignedOut);
    assert_eq!(
        replacement.authenticate(1).unwrap().login(),
        Login::SignedOut
    );
    assert_eq!(
        replacement.broker.finish(reply),
        Err(Rejection::WrongReference)
    );
}

#[test]
fn loss_of_a_reply_does_not_permit_replay() {
    let mut a = TestAdapter::new(7);
    let work = a.preview(1).unwrap();
    let duplicate = a.preview(1).unwrap();
    drop(a.broker.start(&a.caller, work).unwrap());
    assert!(matches!(a.preview(1), Err(Rejection::Stale)));
    assert!(matches!(
        a.broker.start(&a.caller, duplicate),
        Err(Rejection::Stale)
    ));
    assert_eq!(a.store.calls.get(), 1);
}

#[test]
fn delayed_success_cannot_replace_a_newer_expiry() {
    let mut a = TestAdapter::new(7);
    let work = a.preview(1).unwrap();
    let response = a.broker.start(&a.caller, work).unwrap();
    let reply = receive(response, || {
        a.store.status.set(Login::Expired);
        assert_eq!(a.authenticate(2).unwrap().login(), Login::Expired);
    });
    assert_eq!(a.broker.finish(reply), Err(Rejection::Stale));
}

#[test]
fn store_failures_require_explicit_recovery_without_fallback() {
    for status in [
        Login::Locked,
        Login::Unavailable,
        Login::Expired,
        Login::SignedOut,
        Login::Unknown,
    ] {
        let mut a = TestAdapter::new(7);
        a.store.status.set(status);
        assert_eq!(a.authenticate(1).unwrap().login(), status);
        assert_eq!(a.store.calls.get(), 1);
        a.store.status.set(Login::Authenticated);
        assert_eq!(a.authenticate(2).unwrap().login(), Login::Authenticated);
        assert_eq!(a.store.calls.get(), 2);
    }
}

#[test]
fn shared_records_and_diagnostics_discard_all_untrusted_bytes() {
    let mut a = TestAdapter::new(7);
    let record = a.authenticate(1).unwrap();
    assert_eq!(record.to_string(), "reference=7 login=authenticated");
    let mut surfaces = format!("{record} {record:?}");
    for (event, expected) in [
        (
            Diagnostic::provider_error(format!("error\n{CANARY}").as_bytes()),
            "provider-error",
        ),
        (
            Diagnostic::environment(format!("HOME={CANARY}\0").as_bytes()),
            "environment-output",
        ),
        (
            Diagnostic::crash_report(&[b"\xff\0".as_slice(), CANARY.as_bytes()].concat()),
            "crash-report",
        ),
    ] {
        assert_eq!(event.to_string(), expected);
        surfaces.push_str(&format!("{event} {event:?}"));
    }
    a.host().current = Ok(Isolation::Unproven);
    let failure = a.authenticate(2).unwrap_err();
    surfaces.push_str(&format!("{failure} {failure:?}"));
    assert!(!surfaces.contains(CANARY));
}
