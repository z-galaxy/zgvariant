//! Tests of GVariant's unit type, `()`. It's a structure without fields.

use std::{collections::BTreeMap, fmt::Debug};

use serde::{
    Deserialize, Serialize,
    de::{DeserializeOwned, IgnoredAny},
};
use zgvariant::{
    BE, DeserializeDict, LE, SerializeDict, Signature, Structure, StructureBuilder, Type, Variant,
    as_variant,
    serialized::{Context, Data},
    serialized_size, signature, to_bytes, to_bytes_for_signature,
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

/// The encoding of a structure without fields is a zero byte that needs no alignment. The bytes are
/// those that GLib gives.
#[test]
fn encoding() {
    assert_unit(TupleStruct());

    fn assert_unit<T>(unit: T)
    where
        T: Clone + Debug + PartialEq + Serialize + DeserializeOwned + Type,
    {
        let unit = || unit.clone();

        assert_encoding(&unit(), "()", &[0]);
        assert_encoding(&(1u8, unit(), 2u8), "(y()y)", &[1, 0, 2]);
        let nested = ((1u8, unit()), 2u32);
        assert_encoding(&nested, "((y())u)", &[1, 0, 0, 0, 2, 0, 0, 0]);
        // The structure has padding at its end.
        assert_encoding(&(1u32, unit()), "(u())", &[1, 0, 0, 0, 0, 0, 0, 0]);
        // The last byte is the framing offset of the string.
        let after_string = ("a".to_string(), unit());
        assert_encoding(&after_string, "(s())", &[b'a', 0, 0, 2]);

        assert_encoding(&vec![unit(), unit(), unit()], "a()", &[0, 0, 0]);
        assert_encoding(&Vec::<T>::new(), "a()", &[]);
        let dict = BTreeMap::from([(1u8, unit()), (2, unit())]);
        assert_encoding(&dict, "a{y()}", &[1, 0, 2, 0]);

        assert_encoding(&None::<T>, "m()", &[]);
        assert_encoding(&Some(unit()), "m()", &[0]);
        // The last byte is the framing offset of the `Option`.
        assert_encoding(&(Some(unit()), 5u8), "(m()y)", &[0, 5, 1]);
    }
}

/// The data of the enum variants `Tuple()` and `Struct {}` is a structure without fields too.
#[test]
fn enum_variants() {
    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    enum Op {
        Tuple(),
        Struct {},
    }

    let tuple = (Op::Tuple(), 7u32);
    let bytes = [0, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0];
    assert_encoding(&tuple, "((u())u)", &bytes);
    let named = (Op::Struct {}, 7u32);
    let bytes = [1, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0];
    assert_encoding(&named, "((u())u)", &bytes);
}

#[test]
fn invalid_encoding() {
    let ctxt = Context::new(LE, 0);
    // The byte is missing in the first of these, and isn't zero in the second.
    for bytes in [&[][..], &[1]] {
        let data = Data::new(bytes, ctxt);
        data.deserialize::<TupleStruct>().unwrap_err();

        let data = Data::new([bytes, b"\0()"].concat(), ctxt);
        data.deserialize::<Variant<'_>>().unwrap_err();
    }
}

/// The signatures that macros and functions are given can have the unit type in them.
#[test]
fn signature_strings() {
    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    #[zgvariant(signature = "a()")]
    struct Units(Vec<()>);

    #[derive(Debug, PartialEq, SerializeDict, DeserializeDict, Type)]
    #[zgvariant(signature = "a{s()}")]
    struct Flags {
        a: Option<()>,
        b: Option<()>,
    }

    assert_eq!(signature!("()"), "()");
    assert_encoding(&Units(vec![(), ()]), "a()", &[0, 0]);
    // The last bytes are the framing offsets of the key and of the entry.
    let flags = Flags {
        a: Some(()),
        b: None,
    };
    assert_encoding(&flags, "a{s()}", &[b'a', 0, 0, 2, 4]);

    let encoded = to_bytes_for_signature(Context::new(LE, 0), "a()", &vec![(), ()]).unwrap();
    assert_eq!(encoded.bytes(), [0, 0]);
    let decoded: Vec<()> = encoded.deserialize_for_signature("a()").unwrap().0;
    assert_eq!(decoded, [(), ()]);
}

#[test]
fn structure() {
    let unit = StructureBuilder::new().build().unwrap();
    assert_eq!(*unit.signature(), "()");
    assert_eq!(unit.to_string(), "()");

    let encoded = to_bytes(Context::new(LE, 0), &unit).unwrap();
    assert_eq!(encoded.bytes(), [0]);
    let (decoded, len): (Structure<'_>, _) = encoded
        .deserialize_for_dynamic_signature(unit.signature())
        .unwrap();
    assert_eq!(decoded, unit);
    assert_eq!(len, 1);
}

/// A signature that is itself a value can have the unit type in it.
#[test]
fn signature_as_a_value() {
    let ctxt = Context::new(LE, 0);
    let signature = signature!("(a()s)");
    let encoded = to_bytes(ctxt, &signature).unwrap();
    assert_eq!(encoded.bytes(), b"(a()s)\0");
    assert_eq!(encoded.deserialize::<Signature>().unwrap().0, signature);

    let variant = Variant::from(signature);
    let encoded = to_bytes(ctxt, &variant).unwrap();
    assert_eq!(encoded.bytes(), b"(a()s)\0\0g");
    let decoded: Variant<'_> = encoded.deserialize().unwrap().0;
    assert_eq!(decoded, variant);

    let json = serde_json::to_string(&variant).unwrap();
    assert_eq!(json, r#"{"signature":"g","value":"(a()s)"}"#);
    let decoded: Variant<'_> = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, variant);
}

/// Structures are arrays in JSON, so one without fields is an empty array.
#[test]
fn json() {
    let json = r#"{"signature":"()","value":[]}"#;
    let unit: Variant<'_> = serde_json::from_str(json).unwrap();
    assert_eq!(unit.value_signature(), "()");
    assert_eq!(serde_json::to_string(&unit).unwrap(), json);

    for json in [
        r#"{"signature":"()","value":[1]}"#,
        r#"{"signature":"()","value":0}"#,
    ] {
        serde_json::from_str::<Variant<'_>>(json).unwrap_err();
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Type)]
struct TupleStruct();

/// Assert the same as [`assert_bytes`], and that `value` has the signature `signature`, and that it
/// encodes and decodes in a variant too.
fn assert_encoding<T>(value: &T, signature: &str, bytes: &[u8])
where
    T: Debug + PartialEq + Serialize + DeserializeOwned + Type,
{
    assert_eq!(*T::SIGNATURE, signature);
    assert_bytes(value, bytes);

    // The signature of the value is at the end of a variant, after a zero byte.
    let ctxt = Context::new(LE, 0);
    let bytes = [bytes, b"\0", signature.as_bytes()].concat();
    let encoded = to_bytes(ctxt, &as_variant::Serialize(value)).unwrap();
    assert_eq!(encoded.bytes(), bytes);
    let (decoded, _) = encoded
        .deserialize::<as_variant::Deserialize<'_, T>>()
        .unwrap();
    assert_eq!(&decoded.0, value);
    let (variant, _) = encoded.deserialize::<Variant<'_>>().unwrap();
    assert_eq!(*variant.value_signature(), signature);
    assert_eq!(to_bytes(ctxt, &variant).unwrap().bytes(), bytes);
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
