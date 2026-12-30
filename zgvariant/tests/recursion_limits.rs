use serde::Serialize;
use zgvariant::{
    Error, LE, MaxDepthExceeded, Signature, Variant, serialized::Context, to_bytes,
    to_bytes_for_signature,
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

// Each newtype variant adds one structure. Check both sides of the limit of 32 nested structures.
#[test]
fn enum_variants() {
    #[derive(Serialize)]
    enum NewType {
        Number(u32),
        Nested(Box<NewType>),
    }

    for (num_variants, fits) in [(32, true), (33, false)] {
        let value = (1..num_variants).fold(NewType::Number(7), |value, _| {
            NewType::Nested(Box::new(value))
        });
        let signature = (0..num_variants).fold(Signature::U32, |data, _| {
            Signature::structure([Signature::U32, data])
        });
        assert_structures_fit(&value, &signature, num_variants, fits);
    }
}

/// Assert that `value`, the number 7 in `num_variants` nested enum variants, serializes. If `fits`
/// is `false`, the value has too many nested structures. Assert that it fails then.
fn assert_structures_fit<T>(value: &T, signature: &Signature, num_variants: usize, fits: bool)
where
    T: Serialize,
{
    // The indexes of the variants, followed by the number.
    let mut bytes = [1, 0, 0, 0].repeat(num_variants - 1);
    bytes.extend([0, 0, 0, 0, 7, 0, 0, 0]);

    let ctxt = Context::new(LE, 0);
    let encoded = to_bytes_for_signature(ctxt, signature, value);

    if fits {
        assert_eq!(encoded.unwrap().bytes(), bytes);
    } else {
        let error = Error::MaxDepthExceeded(MaxDepthExceeded::Structure);
        assert_eq!(encoded.unwrap_err(), error);
    }
}
