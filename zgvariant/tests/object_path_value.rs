use zgvariant::{
    LE, ObjectPath, OwnedVariant, Variant,
    serialized::{Context, Data},
};

#[macro_use]
mod common {
    include!("common.rs");
}

#[test]
fn object_path_value() {
    let o = ObjectPath::try_from("/hello/world").unwrap();
    basic_type_test!(LE, o, 13, ObjectPath<'_>, 1);

    // As Variant
    let v: Variant<'_> = o.into();
    assert_eq!(v.value_signature(), "o");
    let encoded = value_test!(LE, v, 15);
    let v = encoded.deserialize::<Variant<'_>>().unwrap().0;
    assert_eq!(
        v,
        Variant::ObjectPath(ObjectPath::try_from("/hello/world").unwrap())
    );
}

#[test]
fn invalid_object_path_in_value() {
    // The first 0 terminates the path, and the last one separates the value from its signature. The
    // second one of `mo` terminates the `Maybe`.
    for bytes in [&b"a/b\0\0o"[..], b"a/b\0\0\0mo"] {
        let data = Data::new(bytes, Context::new(LE, 0));

        data.deserialize::<Variant<'_>>().unwrap_err();
        data.deserialize::<OwnedVariant>().unwrap_err();
    }
    let valid = Data::new(&b"/a/b\0\0\0mo"[..], Context::new(LE, 0));
    valid.deserialize::<Variant<'_>>().unwrap();
}
