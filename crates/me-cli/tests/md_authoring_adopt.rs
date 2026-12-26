//! me-A (md-authoring-adopt-md1-strings): `md1::strings` mints through the
//! checked writer, so a card the checked writer refuses is not minted.
//! Keys are the public test keys of `bh1125.rs`.

use mnemonic_engrave::descriptor::{cascade, md1};

const K1: &str = "[dc567276/48h/0h/0h/2h]xpub6DiYrfRwNnjeX4vHsWMajJVFKrbEEnu8gAW9vDuQzgTWEsEHE16sGWeXXUV1LBWQE1yCTmeprSNcqZ3W74hqVdgDbtYHUv3eM4W2TEUhpan/<0;1>/*";

fn built(desc: &str) -> md1::Built {
    md1::build(&cascade::cascade(&cascade::normalise(desc)).unwrap()).unwrap()
}

/// The `indices` of the first multi-family body under `n`.
fn multi_indices(n: &mut md_codec::tree::Node) -> Option<&mut Vec<u8>> {
    use md_codec::tree::Body;
    match &mut n.body {
        Body::MultiKeys { indices, .. } => Some(indices),
        Body::Children(c) => c.iter_mut().find_map(multi_indices),
        _ => None,
    }
}

/// MD-01 shape: a policy that no script can hold (a 21-key
/// `sortedmulti`; consensus allows 20). The unadmitted writer mints it at exit 0, the
/// checked writer refuses. The control line pins that the unadmitted writer still
/// mints, so the refusal below is the adoption's and not an unrelated change.
#[test]
fn me_a_policy_failing_the_type_check_is_not_minted() {
    let mut b = built(&format!("wsh(sortedmulti(1,{K1}))"));
    *multi_indices(&mut b.descriptor.tree).expect("a sortedmulti body") = vec![0; 21];
    md_codec::chunk::split_unadmitted(&b.descriptor)
        .expect("control: the unadmitted writer mints it");
    let e = md1::strings(&b).expect_err("a policy failing the type check must not be minted");
    assert!(
        e.to_string()
            .contains("a multisig of 21 keys is too many for this script (at most 20)"),
        "{e}"
    );
}

/// Control: an ordinary admitted card still mints and decodes.
#[test]
fn me_a_ordinary_card_still_mints() {
    let b = built(&format!("wsh(sortedmulti(1,{K1}))"));
    let s = md1::strings(&b).expect("an ordinary wallet encodes");
    let refs: Vec<&str> = s.iter().map(String::as_str).collect();
    md_codec::reassemble(&refs).expect("decodes");
}
