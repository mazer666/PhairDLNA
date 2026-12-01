//! Tests for the daemon's shared connection budget.

use super::{admit_source, release_source, request_deadline_expired, ConnectionBudget};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};
use std::task::{Context, Waker};
use std::time::Duration;

/// The budget lets the connections in until the bound is reached.
#[test]
fn the_budget_counts_the_connections() {
    let budget = ConnectionBudget::new(2);

    assert!(budget.admits());
    assert!(budget.admits());
    assert!(!budget.admits(), "the third connection is refused");
    assert_eq!(budget.open(), 2);
}

/// A place that is given back lets the next connection in.
#[test]
fn a_place_is_given_back() {
    let budget = ConnectionBudget::new(1);

    assert!(budget.admits());
    assert!(!budget.admits());
    budget.release();
    assert!(budget.admits(), "the place of the connection is free again");
}

#[test]
fn one_source_cannot_exceed_its_connection_cap() {
    let counts = Arc::new(Mutex::new(HashMap::new()));
    let source = IpAddr::V4(Ipv4Addr::LOCALHOST);
    for _ in 0..4 {
        assert!(admit_source(&counts, source));
    }
    assert!(!admit_source(&counts, source));
    release_source(&counts, source);
    assert!(admit_source(&counts, source));
}

#[tokio::test]
async fn request_deadline_expires_at_its_absolute_time() {
    let mut deadline = Box::pin(tokio::time::sleep(Duration::from_millis(1)));
    tokio::time::sleep(Duration::from_millis(5)).await;
    let mut context = Context::from_waker(Waker::noop());
    assert!(request_deadline_expired(&mut deadline, &mut context));
}
