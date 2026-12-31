use std::fmt::Debug;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use zgvariant::{
    Error, LE, MaxDepthExceeded, Signature, Variant,
    serialized::{Context, Data},
    to_bytes, to_bytes_for_signature,
};

#[test]
fn recursion_limits() {
    let ctxt = Context::new(LE, 0);
    // Total container depth exceeds limit (64)
    let mut value = Variant::from(0u8);
    for _ in 0..64 {
        value = Variant::Variant(Box::new(value));
    }
    assert!(matches!(
        to_bytes(ctxt, &value),
        Err(Error::MaxDepthExceeded(MaxDepthExceeded::Container))
    ));

    // Array depth exceeds limit (32)
    let vec = vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
        vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
            vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![vec![
                0u8,
            ]]]]]]]]]]],
        ]]]]]]]]]]],
    ]]]]]]]]]]];
    assert!(matches!(
        to_bytes(ctxt, &vec),
        Err(Error::MaxDepthExceeded(MaxDepthExceeded::Array))
    ));

    // Struct depth exceeds limit (32)
    let tuple = ((((((((((((((((((
        (((((((((((((((0u8,),),),),),),),),),),),),),),),
    ),),),),),),),),),),),),),),),),),);
    assert!(matches!(
        to_bytes(ctxt, &tuple),
        Err(Error::MaxDepthExceeded(MaxDepthExceeded::Structure))
    ));

    // total depth exceeds limit (64) with struct, array and variant.
    let mut value = Variant::from(0u8);
    for _ in 0..32 {
        value = Variant::Variant(Box::new(value));
    }
    let tuple_array =
        (
            ((((((((((((((((vec![vec![vec![vec![vec![vec![vec![vec![vec![
                vec![vec![vec![vec![vec![vec![vec![value]]]]]]],
            ]]]]]]]]],),),),),),),),),),),),),),),),),
        );
    assert!(matches!(
        to_bytes(ctxt, &tuple_array),
        Err(Error::MaxDepthExceeded(MaxDepthExceeded::Container))
    ));

    // TODO:
    //
    // * Test deserializers.
}

// Check both sides of the limit of 32 nested structures. Each newtype variant adds one structure,
// and each struct variant adds two. The unit variant next to them adds one, even though it is only
// its index.
#[test]
fn enum_variants() {
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    enum NewType {
        Unit,
        Number(u32),
        Nested(Box<NewType>),
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    enum Fields {
        Unit,
        Number { value: u32 },
        Nested { value: Box<Fields> },
    }

    let unit_bytes: &[u8] = &[0, 0, 0, 0];
    let number_bytes: &[u8] = &[1, 0, 0, 0, 7, 0, 0, 0];
    // The index of `Nested`.
    let nested_bytes = [2, 0, 0, 0];

    for (num_variants, fits) in [(32, true), (33, false)] {
        let signature = (0..num_variants).fold(Signature::U32, |data, _| {
            Signature::structure([Signature::U32, data])
        });
        for (innermost, bytes) in [
            (NewType::Unit, unit_bytes),
            (NewType::Number(7), number_bytes),
        ] {
            let value =
                (1..num_variants).fold(innermost, |value, _| NewType::Nested(Box::new(value)));
            let bytes = [&nested_bytes.repeat(num_variants - 1), bytes].concat();
            assert_structures_fit(&value, &signature, &bytes, fits);
        }
    }
    for (num_variants, fits) in [(16, true), (17, false)] {
        let signature = (0..num_variants).fold(Signature::U32, |field, _| {
            Signature::structure([Signature::U32, Signature::structure([field])])
        });
        for (innermost, bytes) in [
            (Fields::Unit, unit_bytes),
            (Fields::Number { value: 7 }, number_bytes),
        ] {
            let value = (1..num_variants).fold(innermost, |value, _| Fields::Nested {
                value: Box::new(value),
            });
            let bytes = [&nested_bytes.repeat(num_variants - 1), bytes].concat();
            assert_structures_fit(&value, &signature, &bytes, fits);
        }
    }
}

// The unit type counts as a structure. The parser of signatures agrees with that.
#[test]
fn unit() {
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    enum NewType {
        Unit(()),
        Nested(Box<NewType>),
    }

    for (num_variants, fits) in [(31, true), (32, false)] {
        let unit = Signature::static_structure(&[]);
        let signature =
            (0..num_variants).fold(unit, |data, _| Signature::structure([Signature::U32, data]));
        let value = (1..num_variants).fold(NewType::Unit(()), |value, _| {
            NewType::Nested(Box::new(value))
        });
        // The index of each variant, and the byte of the unit type with 3 bytes of padding.
        let bytes = [[1, 0, 0, 0].repeat(num_variants - 1), vec![0; 8]].concat();
        assert_structures_fit(&value, &signature, &bytes, fits);

        let parsed = Signature::from_bytes(signature.to_string().as_bytes());
        assert_eq!(parsed.is_ok(), fits);
    }
}

/// Assert that `value` serializes to `bytes`, and that these deserialize to `value`. If `fits` is
/// `false`, the value has too many nested structures. Assert that both fail then.
fn assert_structures_fit<T>(value: &T, signature: &Signature, bytes: &[u8], fits: bool)
where
    T: Debug + PartialEq + Serialize + DeserializeOwned,
{
    let ctxt = Context::new(LE, 0);
    let encoded = to_bytes_for_signature(ctxt, signature, value);
    let data = Data::new(bytes, ctxt);
    let decoded = data.deserialize_for_signature::<_, T>(signature);

    if fits {
        assert_eq!(encoded.unwrap().bytes(), bytes);
        let (decoded, len) = decoded.unwrap();
        assert_eq!(&decoded, value);
        assert_eq!(len, bytes.len());
    } else {
        let error = Error::MaxDepthExceeded(MaxDepthExceeded::Structure);
        assert_eq!(encoded.unwrap_err(), error);
        assert_eq!(decoded.unwrap_err(), error);
    }
}
