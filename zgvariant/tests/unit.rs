//! Tests of GVariant's unit type, `()`. It's a structure without fields.

use std::{collections::BTreeMap, fmt::Debug};

use serde::{
    Deserialize, Serialize,
    de::{DeserializeOwned, IgnoredAny},
};
use zgvariant::{
    DeserializeDict, DynamicTuple, DynamicType, Error, LE, OwnedVariant, SerializeDict, Signature,
    Structure, StructureBuilder, Type, Variant, as_variant,
    serialized::{Context, Data},
    serialized_size, signature, to_bytes, to_bytes_for_signature,
};

/// `()`, unit structs and tuple structs without fields are all of the unit type. Its encoding is a
/// zero byte that needs no alignment. The bytes are those that GLib gives.
#[test]
fn encoding() {
    assert_unit(());
    assert_unit(UnitStruct);
    assert_unit(TupleStruct());
    assert_eq!(DynamicTuple(()).signature(), "()");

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

/// zgvariant 2.0 gave units an empty signature, and aligned the containers around them to 8 bytes.
/// A type with an empty signature still encodes that way, so that a program can read older data.
#[test]
fn encoding_of_older_versions() {
    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    #[zgvariant(signature = "")]
    struct OldUnit;

    let value = (1u8, OldUnit, 2u8);
    assert_eq!(value.signature(), "(yy)");
    let encoded = to_bytes(Context::new(LE, 0), &value).unwrap();
    assert_eq!(encoded.bytes(), [1, 0, 2, 0, 0, 0, 0, 0]);
    assert_eq!(encoded.deserialize().unwrap(), (value, 8));

    let values = vec![(1u8, OldUnit), (2, OldUnit)];
    let encoded = to_bytes(Context::new(LE, 0), &values).unwrap();
    let bytes = [1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0];
    assert_eq!(encoded.bytes(), bytes);
    assert_eq!(encoded.deserialize().unwrap(), (values, 16));
}

#[test]
fn invalid_encoding() {
    let ctxt = Context::new(LE, 0);
    // The byte is missing in the first of these, and isn't zero in the second.
    for bytes in [&[][..], &[1]] {
        let data = Data::new(bytes, ctxt);
        data.deserialize::<()>().unwrap_err();
        data.deserialize::<UnitStruct>().unwrap_err();
        data.deserialize::<TupleStruct>().unwrap_err();

        let data = Data::new([bytes, b"\0()"].concat(), ctxt);
        data.deserialize::<Variant<'_>>().unwrap_err();
    }
}

/// To deserialize an untagged enum, Serde reads the data into a buffer first, through
/// `deserialize_any`. The buffer has to get a unit for `()`. Otherwise, `Value::Unit(())` does not
/// match.
#[test]
fn through_a_buffer() {
    #[derive(Debug, PartialEq, Deserialize)]
    #[serde(untagged)]
    enum Value {
        Number(u8),
        Unit(()),
    }

    let data = Data::new(&[0, 7], Context::new(LE, 0));
    let (values, _) = data
        .deserialize_for_signature::<_, (Value, Value)>(<((), u8)>::SIGNATURE)
        .unwrap();
    assert_eq!(values, (Value::Unit(()), Value::Number(7)));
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

#[test]
fn conversions() {
    #[derive(Debug, PartialEq, Type, Variant, OwnedVariant)]
    struct WithUnit {
        unit: (),
        number: u8,
    }

    #[derive(Debug, PartialEq, Type, Variant, OwnedVariant)]
    struct Newtype(());

    let unit = Variant::from(());
    assert_eq!(unit.value_signature(), "()");
    assert_eq!(unit, StructureBuilder::new().build().unwrap().into());
    assert_eq!(<()>::try_from(&unit), Ok(()));
    assert_eq!(<()>::try_from(unit.try_to_owned().unwrap()), Ok(()));
    assert_eq!(<()>::try_from(unit), Ok(()));

    let array = Variant::from(vec![(), ()]);
    assert_eq!(array.value_signature(), "a()");
    assert_eq!(Vec::<()>::try_from(array), Ok(vec![(), ()]));

    let new = || WithUnit {
        unit: (),
        number: 7,
    };
    let variant = Variant::from(new());
    assert_eq!(variant, Variant::from(((), 7u8)));
    assert_eq!(WithUnit::try_from(variant), Ok(new()));
    let variant = OwnedVariant::try_from(new()).unwrap();
    assert_eq!(WithUnit::try_from(variant), Ok(new()));

    let variant = Variant::from(Newtype(()));
    assert_eq!(variant, Variant::from(()));
    assert_eq!(Newtype::try_from(variant), Ok(Newtype(())));
    let variant = OwnedVariant::try_from(Newtype(())).unwrap();
    assert_eq!(variant, OwnedVariant::from(()));
    assert_eq!(Newtype::try_from(variant), Ok(Newtype(())));

    // Nothing else is a unit.
    for variant in [Variant::from(0u8), Variant::from((0u8,))] {
        assert_eq!(<()>::try_from(&variant), Err(Error::IncorrectType));
        assert_eq!(<()>::try_from(variant), Err(Error::IncorrectType));
    }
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

/// `()` and unit structs are a `null` in JSON. Structures without fields are an empty array, as all
/// other structures are arrays there.
#[test]
fn json() {
    let unit = Variant::from(());
    let json = serde_json::to_string(&unit).unwrap();
    assert_eq!(json, r#"{"signature":"()","value":[]}"#);
    let json_of_unit = serde_json::to_string(&as_variant::Serialize(&())).unwrap();
    assert_eq!(json_of_unit, r#"{"signature":"()","value":null}"#);

    for json in [&json, &json_of_unit] {
        let decoded: Variant<'_> = serde_json::from_str(json).unwrap();
        assert_eq!(decoded, unit, "{json}");
    }
    let decoded: as_variant::Deserialize<'_, ()> = serde_json::from_str(&json_of_unit).unwrap();
    assert_eq!(decoded.0, ());

    for json in [
        r#"{"signature":"()","value":[1]}"#,
        r#"{"signature":"()","value":0}"#,
        r#"{"signature":"(y)","value":null}"#,
    ] {
        serde_json::from_str::<Variant<'_>>(json).unwrap_err();
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Type)]
struct UnitStruct;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Type)]
struct TupleStruct();

/// Assert that `value` has the signature `signature` and the little-endian encoding `bytes`, and
/// that it decodes from them, both on its own and in a variant.
fn assert_encoding<T>(value: &T, signature: &str, bytes: &[u8])
where
    T: Debug + PartialEq + Serialize + DeserializeOwned + Type,
{
    assert_eq!(*T::SIGNATURE, signature);

    let ctxt = Context::new(LE, 0);
    let encoded = to_bytes(ctxt, value).unwrap();
    assert_eq!(encoded.bytes(), bytes);
    assert_eq!(*serialized_size(ctxt, value).unwrap(), bytes.len());

    let (decoded, len) = encoded.deserialize::<T>().unwrap();
    assert_eq!(&decoded, value);
    assert_eq!(len, bytes.len());

    let (IgnoredAny, len) = encoded.deserialize_for_signature(T::SIGNATURE).unwrap();
    assert_eq!(len, bytes.len());

    // The signature of the value is at the end of a variant, after a zero byte.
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
