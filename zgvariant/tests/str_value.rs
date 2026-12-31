use zgvariant::{
    Error, LE, Variant,
    serialized::{Context, Data},
    to_bytes,
};

#[macro_use]
mod common {
    include!("common.rs");
}

#[test]
fn str_value() {
    let string = String::from("hello world");
    basic_type_test!(LE, string, 12, String, 1);

    let string = "hello world";
    basic_type_test!(LE, string, 12, &str, 1);

    // As Variant
    let v: Variant<'_> = string.into();
    assert_eq!(v.value_signature(), "s");
    assert_eq!(v, Variant::new("hello world"));
    value_test!(LE, v, 14);

    let v: String = v.try_into().unwrap();
    assert_eq!(v, "hello world");

    // Characters are treated as strings
    basic_type_test!(LE, 'c', 2, char, 1);

    // As Variant
    let v: Variant<'_> = "c".into();
    assert_eq!(v.value_signature(), "s");
    let ctxt = Context::new(LE, 0);
    let encoded = to_bytes(ctxt, &v).unwrap();
    assert_eq!(encoded.len(), 4);
    let (v, _) = encoded.deserialize::<Variant<'_>>().unwrap();
    assert_eq!(v, Variant::new("c"));
}

#[test]
fn bytes_that_are_no_string() {
    let decode = |bytes: &[u8]| {
        let data = Data::new([bytes, &[0]].concat(), Context::new(LE, 0));
        data.deserialize::<String>().map(|(string, _)| string)
    };

    assert_eq!(decode("höher".as_bytes()).unwrap(), "höher");
    for with_nul in [&b"\0"[..], b"a\0b", "ö\0".as_bytes()] {
        let error = decode(with_nul).unwrap_err();
        assert_eq!(
            error.to_string(),
            "invalid value: null byte, expected a string without null bytes"
        );
    }
    for not_utf8 in [&b"a\xff"[..], b"\0\xff"] {
        assert!(matches!(decode(not_utf8).unwrap_err(), Error::Utf8(_)));
    }
}
