use std::collections::HashMap;

use zgvariant::{
    Dict, Error, LE, Signature, StructureBuilder, Type, Variant, as_variant,
    serialized::{Context, Data},
    signature, to_bytes,
};

#[macro_use]
mod common {
    include!("common.rs");
}

#[test]
fn signature() {
    let sig: Signature = signature!("yys");

    // Structure will always add () around the signature if it's a struct.
    basic_type_test!(LE, sig, 6, Signature, 1);

    // As Variant
    let v: Variant<'_> = sig.into();
    assert_eq!(v.value_signature(), "g");
    let encoded = value_test!(LE, v, 8);
    let v = encoded.deserialize::<Variant<'_>>().unwrap().0;
    assert_eq!(v, Variant::Signature(signature!("yys")));
}

/// The signature of the value in a variant can have 255 bytes, those of the parentheses of a
/// structure included.
#[test]
fn longest_signature_in_a_variant() {
    let ctxt = Context::new(LE, 0);
    let structure = |num_fields| {
        let builder = StructureBuilder::new();
        let builder = (0..num_fields).fold(builder, |builder, _| builder.add_field(7_u8));

        Variant::from(builder.build().unwrap())
    };
    let encoding = |num_fields| {
        let mut bytes = vec![7; num_fields];
        bytes.extend(format!("\0({})", "y".repeat(num_fields)).as_bytes());

        Data::new(bytes, ctxt)
    };

    let encoded = to_bytes(ctxt, &structure(253)).unwrap();
    assert_eq!(encoded.bytes(), encoding(253).bytes());
    let decoded: Variant<'_> = encoded.deserialize().unwrap().0;
    assert_eq!(decoded, structure(253));

    #[derive(serde::Serialize)]
    struct Wide;
    impl Type for Wide {
        const SIGNATURE: &'static Signature = &Signature::static_structure(&[&Signature::U8; 254]);
    }

    for error in [
        to_bytes(ctxt, &structure(254)).unwrap_err(),
        to_bytes(ctxt, &as_variant::Serialize(&Wide)).unwrap_err(),
        encoding(254).deserialize::<Variant<'_>>().unwrap_err(),
        encoding(254)
            .deserialize::<as_variant::Deserialize<'_, u8>>()
            .err()
            .unwrap(),
    ] {
        assert_eq!(
            error.to_string(),
            "invalid length 256, expected a signature of at most 255 bytes"
        );
    }
}

/// A variant's signature must describe exactly one type.
#[test]
fn variants_of_no_type_or_several() {
    let ctxt = Context::new(LE, 0);
    // A variant whose value is 2 bytes.
    let variant = |signature| Data::new(format!("\x07\x08\0{signature}").into_bytes(), ctxt);

    let expected = Variant::new((7_u8, 8_u8));
    let data = variant("(yy)");
    assert_eq!(data.deserialize::<Variant<'_>>().unwrap().0, expected);

    for signature in ["yy", "(y)(y)"] {
        assert!(matches!(
            variant(signature).deserialize::<Variant<'_>>(),
            Err(Error::SignatureParse(_))
        ));
    }
    assert!(matches!(
        variant("yy").deserialize::<as_variant::Deserialize<'_, (u8, u8)>>(),
        Err(Error::SignatureParse(_))
    ));

    #[derive(serde::Serialize, Type)]
    #[zgvariant(signature = "")]
    struct NoType;
    assert!(matches!(
        to_bytes(ctxt, &as_variant::Serialize(&NoType)),
        Err(Error::SignatureParse(_))
    ));
}

/// Maybes count toward the limit of 64 nested containers in a signature.
#[test]
fn nested_maybes() {
    let ctxt = Context::new(LE, 0);
    let decode = |outer, maybes| {
        let signature = format!("{outer}{}y", "m".repeat(maybes));
        let data = Data::new([signature.as_bytes(), b"\0"].concat(), ctxt);

        data.deserialize::<Signature>()
            .map(|(decoded, _)| assert_eq!(decoded, signature.as_str()))
    };

    decode("", 64).unwrap();
    decode("a", 63).unwrap();
    // Without the limit, the last one would overflow the stack.
    for (outer, maybes) in [("", 65), ("a", 64), ("", 1_000_000)] {
        let error = decode(outer, maybes).unwrap_err();
        assert_eq!(error.to_string(), "Invalid signature");
    }
}

/// A `Dict` with signatures as keys still has all of its entries after it's encoded and decoded.
#[test]
fn signatures_as_keys() {
    let map: HashMap<Signature, u8> = ["y", "s", "as", "(yy)", "(ys)"]
        .iter()
        .zip(0..)
        .map(|(signature, n)| (signature.parse().unwrap(), n))
        .collect();

    let encoded = to_bytes(Context::new(LE, 0), &Variant::from(Dict::from(map.clone()))).unwrap();
    let Variant::Dict(dict) = encoded.deserialize().unwrap().0 else {
        panic!("not a dictionary");
    };
    assert_eq!(HashMap::<Signature, u8>::try_from(dict).unwrap(), map);
}
