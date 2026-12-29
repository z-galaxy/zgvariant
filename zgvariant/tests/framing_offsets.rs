//! Tests of the framing offsets that containers have at their end.

use zgvariant::{
    Error, LE, OwnedVariant, StructureBuilder, Variant,
    serialized::{Context, Data},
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
