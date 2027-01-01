//! The link stays on this machine (FR-024).

#![cfg(test)]

use std::net::{Ipv4Addr, SocketAddr};

use link::{Listener, is_local};

#[test]
fn safety_link_listens_on_loopback_only() {
    let listener = Listener::bind(0).unwrap();
    let address = listener.local_addr().unwrap();
    assert_eq!(address.ip(), Ipv4Addr::LOCALHOST);
    assert!(Listener::bind(address.port()).is_err(), "the port is taken");
}

#[test]
fn safety_link_peer_that_is_not_loopback_refused() {
    for (peer, local) in [
        ("127.0.0.1:1", true),
        ("127.8.9.10:1", true),
        ("[::1]:1", true),
        ("[::ffff:127.0.0.1]:1", true),
        ("0.0.0.0:1", false),
        ("192.168.1.10:1", false),
        ("10.0.0.1:1", false),
        ("8.8.8.8:1", false),
        ("[::ffff:192.168.1.10]:1", false),
        ("[fe80::1]:1", false),
    ] {
        let peer: SocketAddr = peer.parse().unwrap();
        assert_eq!(is_local(peer), local, "{peer}");
    }
}
