use std::fmt::Debug;

use serde::{
    Deserialize, Serialize,
    de::{DeserializeOwned, IgnoredAny},
};
use zgvariant::{
    BE, LE, Type,
    serialized::{Context, Data},
    serialized_size, to_bytes,
};

#[test]
fn unit() {
    let ctxt = Context::new(BE, 0);
    let encoded = to_bytes(ctxt, &()).unwrap();
    // Unlike D-Bus, GVariant has no true zero-byte encoding: the unit type is represented the
    // same way an empty fixed-size array is, as a single (unused) padding byte.
    assert_eq!(encoded.len(), 1, "invalid encoding using `to_bytes`");
    let _: () = encoded
        .deserialize()
        .expect("invalid decoding using `from_slice`")
        .0;
}

// The encoding of a unit struct is a zero byte, the same as that of `()`.
#[test]
fn unit_struct() {
    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    struct Marker;

    assert_bytes(&Marker, &[0]);
    assert_bytes(&vec![Marker, Marker], &[0, 0]);
    // The last byte is the framing offset of the `Option`.
    assert_bytes(&(Some(Marker), 9u8), &[0, 9, 1]);

    let data = Data::new(&[1], Context::new(LE, 0));
    data.deserialize::<Marker>().unwrap_err();
}

// The encoding of a structure without fields is a zero byte, the same as that of `()`. The bytes
// are those that GLib gives.
#[test]
fn structure_without_fields() {
    // An empty tuple struct has the signature of such a structure.
    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    struct Marker();

    // So has the data of these variants.
    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    enum Op {
        Tuple(),
        Struct {},
    }

    assert_bytes(&Marker(), &[0]);
    assert_bytes(&(1u8, Marker(), 7u32), &[1, 0, 0, 0, 7, 0, 0, 0]);
    // The last byte is the framing offset of the string.
    let after_string = ("abc".to_string(), Marker());
    assert_bytes(&after_string, &[b'a', b'b', b'c', 0, 0, 4]);

    assert_bytes(&vec![Marker(), Marker(), Marker()], &[0, 0, 0]);
    assert_bytes(&None::<Marker>, &[]);
    assert_bytes(&Some(Marker()), &[0]);
    // The last byte is the framing offset of the `Option`.
    assert_bytes(&(Some(Marker()), 5u8), &[0, 5, 1]);

    let tuple = (Op::Tuple(), 7u32);
    assert_bytes(&tuple, &[0, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0]);
    let named = (Op::Struct {}, 7u32);
    assert_bytes(&named, &[1, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0]);

    // The byte is missing in the first of these, and isn't zero in the second.
    for bytes in [&[][..], &[1]] {
        let data = Data::new(bytes, Context::new(LE, 0));
        data.deserialize::<Marker>().unwrap_err();
    }
}

/// Assert that the little-endian encoding of `value` is `bytes`, and that it decodes from them.
fn assert_bytes<T>(value: &T, bytes: &[u8])
where
    T: Debug + PartialEq + Serialize + DeserializeOwned + Type,
{
    let ctxt = Context::new(LE, 0);
    let encoded = to_bytes(ctxt, value).unwrap();
    assert_eq!(encoded.bytes(), bytes);
    assert_eq!(*serialized_size(ctxt, value).unwrap(), bytes.len());

    let (decoded, len) = encoded.deserialize::<T>().unwrap();
    assert_eq!(&decoded, value);
    assert_eq!(len, bytes.len());

    let (IgnoredAny, len) = encoded.deserialize_for_signature(T::SIGNATURE).unwrap();
    assert_eq!(len, bytes.len());
}
