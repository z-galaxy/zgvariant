//! Tests of values that don't fit the signature that they are serialized with.

use serde::Serialize;
use zgvariant::{Error, LE, Variant, serialized::Context, to_bytes_for_signature};

/// `y` is the signature of a struct without fields.
#[test]
fn fields_as_a_byte() {
    #[derive(Serialize)]
    struct Fields {
        field: u8,
    }
    #[derive(Serialize)]
    struct NoFields {}

    for error in [
        error("y", &Fields { field: 1 }),
        error("y", &(1u8, 2u8)),
        error("y", &Variant::from(1u8)),
    ] {
        assert!(matches!(error, Error::SignatureMismatch(..)), "{error:?}");
    }
    let encoded = to_bytes_for_signature(Context::new(LE, 0), "y", &NoFields {}).unwrap();
    assert_eq!(encoded.bytes(), [0]);
}

/// The fields of a tuple have no names to use as the keys of a dictionary.
#[test]
fn tuple_as_a_dictionary() {
    for error in [error("a{sy}", &(1u8, 2u8)), error("a{sy}", &[0u8; 0])] {
        assert!(matches!(error, Error::SignatureMismatch(..)), "{error:?}");
    }
}

fn error<T>(signature: &str, value: &T) -> Error
where
    T: Serialize,
{
    to_bytes_for_signature(Context::new(LE, 0), signature, value).unwrap_err()
}
