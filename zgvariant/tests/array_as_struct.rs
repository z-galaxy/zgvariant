//! Tests of types with the signature of an array whose elements are their fields.

use serde::{Deserialize, Serialize};
use zgvariant::{LE, Type, serialized::Context, to_bytes};

#[test]
fn round_trip() {
    let pair = |n: u8| Pair(format!("first {n}"), format!("second {n}"));
    let encoded = to_bytes(Context::new(LE, 0), &pair(1)).unwrap();
    assert_eq!(encoded.deserialize().unwrap(), (pair(1), encoded.len()));

    let pairs = vec![pair(1), pair(2), pair(3)];
    let encoded = to_bytes(Context::new(LE, 0), &pairs).unwrap();
    assert_eq!(encoded.deserialize().unwrap(), (pairs, encoded.len()));
}

#[test]
fn any_number_of_elements() {
    let elements = ["a", "bb", "ccc", "dddd"];

    for len in 0..=elements.len() {
        let elements = &elements[..len];
        let element = |i: usize| elements.get(i).copied().unwrap_or_default().to_string();
        let encoded = to_bytes(Context::new(LE, 0), &(elements, 42u32)).unwrap();

        let (decoded, _): ((UpToThree, u32), _) = encoded.deserialize().unwrap();
        let expected = UpToThree {
            first: element(0),
            second: element(1),
            third: element(2),
        };
        assert_eq!(decoded, (expected, 42));

        let decoded = encoded.deserialize::<(Pair, u32)>();
        if len < 2 {
            decoded.unwrap_err();
        } else {
            assert_eq!(decoded.unwrap().0, (Pair(element(0), element(1)), 42));
        }
    }
}

/// Serde asks for two elements, and not whether there are more.
#[derive(Debug, Deserialize, PartialEq, Serialize, Type)]
#[zgvariant(signature = "as")]
struct Pair(String, String);

/// Serde asks for all three elements, even after it got `None` for one of them.
#[derive(Debug, Default, Deserialize, PartialEq, Type)]
#[serde(default)]
#[zgvariant(signature = "as")]
struct UpToThree {
    first: String,
    second: String,
    third: String,
}
