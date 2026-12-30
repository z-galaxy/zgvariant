//! Tests of the framing offsets that containers have at their end.

use std::fmt::Debug;

use serde::{Serialize, de::DeserializeOwned};
use zgvariant::{
    Error, LE, OwnedVariant, StructureBuilder, Type, Variant,
    serialized::{Context, Data},
    to_bytes,
};

#[test]
fn structure_without_room_for_its_offsets() {
    // Each offset takes 2 bytes in a structure of this size. So it has room for the offsets of 128
    // strings, and for 1 byte: that of the last string, which has no offset.
    let structure = [0; 257];

    let strings = |n| decode(&structure, &format!("({})", "s".repeat(n)));
    assert_eq!(*strings(129).unwrap(), empty_strings(129));
    assert_eq!(strings(130).unwrap_err(), Error::MissingFramingOffset);
}

#[test]
fn offset_near_the_end_of_the_address_space() {
    // From 64 KiB on, a container has offsets of 4 bytes. The largest one is `usize::MAX` on 32-bit
    // platforms, so it overflows there if the container starts after some padding.
    let pair = [vec![0; 0x1_0000], vec![0xff; 4]].concat();
    let structure = [&[0; 8], &pair[..]].concat();
    let error = decode(&structure, "(y(st))").unwrap_err();
    assert_eq!(error, Error::OutOfBounds);

    // The end of the only entry comes after it.
    let entry_end = u32::try_from(pair.len()).unwrap().to_le_bytes();
    let dictionary = [&structure[..], &entry_end].concat();
    let error = decode(&dictionary, "(ya{st})").unwrap_err();
    assert_eq!(error, Error::OutOfBounds);
}

#[test]
fn children_that_take_no_bytes_have_offsets() {
    let nothing = None::<String>;
    let empty = Vec::<u8>::new();

    // The expected bytes are those that GLib gives.
    check(&vec![nothing.clone()], &[0]);
    check(&vec![empty.clone(); 3], &[0, 0, 0]);
    // The last field of a structure has no offset.
    check(&(nothing.clone(), empty.clone()), &[0]);
    check(&(empty.clone(), nothing.clone(), empty.clone()), &[0, 0]);

    // Without children, there are no offsets.
    check(&Vec::<Vec<u8>>::new(), &[]);
}

/// A structure of `n` empty strings.
fn empty_strings(n: usize) -> Variant<'static> {
    let mut structure = StructureBuilder::new();
    for _ in 0..n {
        structure.push_field("");
    }

    structure.build().unwrap().into()
}

/// Decode the variant that has the signature `signature` and `value` as the bytes of its value.
fn decode(value: &[u8], signature: &str) -> zgvariant::Result<OwnedVariant> {
    let bytes = [value, b"\0", signature.as_bytes()].concat();
    let data = Data::new(&bytes[..], Context::new(LE, 0));
    let (value, _): (Variant<'_>, _) = data.deserialize()?;

    OwnedVariant::try_from(value)
}

/// Check that `value` is encoded as `bytes`, and that these are decoded as `value`.
fn check<T>(value: &T, bytes: &[u8])
where
    T: Type + Serialize + DeserializeOwned + PartialEq + Debug,
{
    let encoded = to_bytes(Context::new(LE, 0), value).unwrap();
    assert_eq!(encoded.bytes(), bytes, "{value:?}");
    let (decoded, len): (T, _) = encoded.deserialize().unwrap();
    assert_eq!((&decoded, len), (value, bytes.len()));
}
