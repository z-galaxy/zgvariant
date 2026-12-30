use std::{collections::BTreeMap, fmt::Debug};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use zgvariant::{
    BE, Error, LE, Type,
    serialized::{Context, Data},
    to_bytes, to_bytes_for_signature,
};

#[macro_use]
mod common {
    include!("common.rs");
}

#[test]
fn enums() {
    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    enum Unit {
        Variant1,
        Variant2,
        Variant3,
    }

    let ctxts_n_expected_lens = [
        (Context::new(zgvariant::BE, 0), 4usize),
        (Context::new(zgvariant::BE, 1), 7),
        (Context::new(zgvariant::BE, 2), 6),
        (Context::new(zgvariant::BE, 3), 5),
        (Context::new(zgvariant::BE, 4), 4),
    ];
    for (ctxt, expected_len) in ctxts_n_expected_lens {
        let encoded = to_bytes_for_signature(ctxt, "u", &Unit::Variant2).unwrap();
        assert_eq!(encoded.len(), expected_len);
        let decoded: Unit = encoded.deserialize_for_signature("u").unwrap().0;
        assert_eq!(decoded, Unit::Variant2);
    }

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    enum NewType<'s> {
        Variant1(&'s str),
        Variant2(&'s str),
        Variant3(&'s str),
    }

    let ctxts_n_expected_lens = [
        (Context::new(zgvariant::BE, 0), 10usize),
        (Context::new(zgvariant::BE, 1), 13),
        (Context::new(zgvariant::BE, 2), 12),
        (Context::new(zgvariant::BE, 3), 11),
        (Context::new(zgvariant::BE, 4), 10),
    ];
    for (ctxt, expected_len) in ctxts_n_expected_lens {
        let encoded = to_bytes_for_signature(ctxt, "(us)", &NewType::Variant2("hello")).unwrap();
        assert_eq!(encoded.len(), expected_len);
        let decoded: NewType<'_> = encoded.deserialize_for_signature("(us)").unwrap().0;
        assert_eq!(decoded, NewType::Variant2("hello"));
    }

    #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
    enum Structs {
        Tuple(u8, u32),
        Struct { y: u8, t: u32 },
    }

    let ctxts_n_expected_lens = [
        (Context::new(zgvariant::BE, 0), 12usize),
        (Context::new(zgvariant::BE, 1), 15),
        (Context::new(zgvariant::BE, 2), 14),
        (Context::new(zgvariant::BE, 3), 13),
        (Context::new(zgvariant::BE, 4), 12),
    ];
    // TODO: Provide convenience API to create complex signatures
    let signature = "(u(yu))";
    for (ctxt, expected_len) in ctxts_n_expected_lens {
        let encoded = to_bytes_for_signature(ctxt, signature, &Structs::Tuple(42, 42)).unwrap();
        assert_eq!(encoded.len(), expected_len);
        let decoded: Structs = encoded.deserialize_for_signature(signature).unwrap().0;
        assert_eq!(decoded, Structs::Tuple(42, 42));

        let s = Structs::Struct { y: 42, t: 42 };
        let encoded = to_bytes_for_signature(ctxt, signature, &s).unwrap();
        assert_eq!(encoded.len(), expected_len);
        let decoded: Structs = encoded.deserialize_for_signature(signature).unwrap().0;
        assert_eq!(decoded, Structs::Struct { y: 42, t: 42 });
    }
}

// A unit variant is no structure. If it could serialize with the signature of one that starts with
// a string, the data would hold the index of the variant in place of that string.
#[test]
fn unit_variant_with_signature_of_structure() {
    assert_mismatch("(s)", &Unit::First);
}

// With a signature written by hand, an enum can have unit variants next to those that hold data.
// The encoding of a unit variant is its index alone. That isn't what the signature says, but
// zgvariant decodes it. The index has the alignment of the structure in the signature.
#[test]
fn unit_variant_next_to_data() {
    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    #[zgvariant(signature = "(ut)")]
    enum Limit {
        None,
        Bytes(u64),
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    enum Op {
        Set(Limit),
    }

    let ctxt = Context::new(LE, 0);
    let encoded = to_bytes(ctxt, &Limit::None).unwrap();
    assert_eq!(encoded.bytes(), [0, 0, 0, 0]);
    let (decoded, len) = encoded.deserialize::<Limit>().unwrap();
    assert_eq!((decoded, len), (Limit::None, 4));

    let value = (
        (7u8, Limit::None),
        vec![Limit::None, Limit::None, Limit::Bytes(5), Limit::None],
        Op::Set(Limit::None),
    );
    let encoded = to_bytes(ctxt, &value).unwrap();
    let (decoded, len) = encoded.deserialize().unwrap();
    assert_eq!(value, decoded);
    assert_eq!(len, encoded.len());
}

// Each variant is a structure. No more than 32 structures can be nested, but an array or a dict can
// hold more variants than that.
#[test]
fn arrays_of_variants_with_data() {
    let variants = |_| [NewType::Name("a".into()), NewType::Path("bc".into())];
    let tuples = |_| [(0u32, "a"), (1, "bc")];
    assert_same_encoding(
        &(0..20).flat_map(variants).collect::<Vec<_>>(),
        &(0..20).flat_map(tuples).collect::<Vec<_>>(),
    );

    let variants = |_| {
        [
            Fields::Tuple(7, "a".into()),
            Fields::Struct {
                id: 8,
                name: "bc".into(),
            },
        ]
    };
    let tuples = |_| [(0u32, (7u8, "a")), (1, (8, "bc"))];
    assert_same_encoding(
        &(0..20).flat_map(variants).collect::<Vec<_>>(),
        &(0..20).flat_map(tuples).collect::<Vec<_>>(),
    );

    let variants = (0..40u8).map(|key| (key, NewType::Path("bc".into())));
    let tuples = (0..40u8).map(|key| (key, (1u32, "bc")));
    assert_same_encoding(
        &variants.collect::<BTreeMap<_, _>>(),
        &tuples.collect::<BTreeMap<_, _>>(),
    );
}

#[test]
fn newtype_variants_of_structures() {
    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    enum Op {
        Add(Item),
        Remove(Item),
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    struct Item(u8, String);

    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    enum Nested {
        First(Fields),
        Second(Fields),
    }

    assert_same_encoding(&Op::Remove(Item(7, "a".into())), &(1u32, (7u8, "a")));
    assert_same_encoding(
        &vec![
            Op::Add(Item(7, "a".into())),
            Op::Remove(Item(8, "bc".into())),
        ],
        &vec![(0u32, (7u8, "a")), (1, (8, "bc"))],
    );
    assert_same_encoding(
        &vec![
            Nested::First(Fields::Tuple(7, "a".into())),
            Nested::Second(Fields::Tuple(8, "bc".into())),
        ],
        &vec![(0u32, (0u32, (7u8, "a"))), (1, (0, (8, "bc")))],
    );
}

// A signature written by hand can have a structure around the data of a newtype variant that holds
// no structure. An array or an FD, for example, doesn't serialize with such a signature. The same
// signature is right for a structure of one field.
#[test]
fn structure_around_data() {
    #[derive(Serialize)]
    enum Op<T> {
        Set(T),
    }

    #[derive(Serialize)]
    struct OneField<T> {
        value: T,
    }

    let ctxt = Context::new(LE, 0);

    assert_mismatch("(u(as))", &Op::Set(vec!["a"]));

    assert_mismatch("(u(s))", &Op::Set(Unit::First));
    let value = Op::Set(OneField { value: Unit::First });
    let encoded = to_bytes_for_signature(ctxt, "(u(s))", &value).unwrap();
    assert_eq!(encoded.bytes(), b"\0\0\0\0First\0");

    #[cfg(unix)]
    {
        // An FD serializes as an `i32`.
        let error = to_bytes_for_signature(ctxt, "(u(h))", &Op::Set(0i32)).unwrap_err();
        assert!(matches!(error, Error::UnsupportedType(_)), "{error:?}");
    }
}

// A signature written by hand can have the fields of a variant right after its index. A variant
// only serializes to this layout: it doesn't deserialize from it.
#[test]
fn fields_after_index() {
    let value = Fields::Tuple(7, "a".into());
    let encoded = to_bytes_for_signature(Context::new(LE, 0), "(uys)", &value).unwrap();

    assert_eq!(encoded.bytes(), [0, 0, 0, 0, 7, b'a', 0]);
}

// The bytes are those that GLib gives for the tuples that the variants stand for.
#[test]
fn framing_offsets_of_fields() {
    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    enum Named {
        Tuple(String, u8),
        Struct { name: String, id: u8 },
    }

    // The last byte is the framing offset of the name. It counts from the first field.
    assert_bytes(
        &Named::Tuple("a".into(), 7),
        &(0u32, ("a", 7u8)),
        &[0, 0, 0, 0, b'a', 0, 7, 2],
    );
    let named = Named::Struct {
        name: "bc".into(),
        id: 8,
    };
    assert_bytes(
        &named,
        &(1u32, ("bc", 8u8)),
        &[1, 0, 0, 0, b'b', b'c', 0, 8, 3],
    );
}

// The bytes are those that GLib gives for the tuples that the variants stand for.
#[test]
fn padding_at_the_end() {
    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    enum Byte {
        First(u8),
        Second(u8),
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    enum Bytes {
        Tuple(u8, u8),
        Struct { first: u8, second: u8 },
    }

    assert_bytes(&Byte::Second(7), &(1u32, 7u8), &[1, 0, 0, 0, 7, 0, 0, 0]);
    assert_bytes(
        &Some(Byte::Second(7)),
        &Some((1u32, 7u8)),
        &[1, 0, 0, 0, 7, 0, 0, 0],
    );
    assert_bytes(
        &vec![Byte::First(7), Byte::Second(8)],
        &vec![(0u32, 7u8), (1, 8)],
        &[0, 0, 0, 0, 7, 0, 0, 0, 1, 0, 0, 0, 8, 0, 0, 0],
    );
    assert_bytes(
        &(Byte::Second(7), 8u8),
        &((1u32, 7u8), 8u8),
        &[1, 0, 0, 0, 7, 0, 0, 0, 8, 0, 0, 0],
    );
    assert_bytes(
        &Bytes::Tuple(7, 8),
        &(0u32, (7u8, 8u8)),
        &[0, 0, 0, 0, 7, 8, 0, 0],
    );
    let bytes = Bytes::Struct {
        first: 7,
        second: 8,
    };
    assert_bytes(&bytes, &(1u32, (7u8, 8u8)), &[1, 0, 0, 0, 7, 8, 0, 0]);

    // zgvariant 2.0 encoded a variant without this padding.
    let unpadded = Data::new(&[1, 0, 0, 0, 7], Context::new(LE, 0));
    unpadded.deserialize::<Byte>().unwrap_err();
}

// The data of this variant is a zero byte, so the variant has padding at its end too.
#[test]
fn newtype_variant_of_unit_struct() {
    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    enum Op {
        Reset(Marker),
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    struct Marker;

    assert_same_encoding(&(Op::Reset(Marker), 9u8), &((0u32, ()), 9u8));
}

// The data of each of these variants is a structure without fields: a zero byte. The bytes are
// those that GLib gives for the tuples that the variants stand for.
#[test]
fn variants_without_fields() {
    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    enum Op {
        Reset(Marker),
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    struct Marker();

    #[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
    enum Empty {
        Tuple(),
        Struct {},
    }

    assert_bytes(
        &(Op::Reset(Marker()), 9u8),
        &((0u32, Marker()), 9u8),
        &[0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0],
    );
    assert_bytes(
        &vec![Empty::Struct {}, Empty::Tuple()],
        &vec![(1u32, Marker()), (0, Marker())],
        &[1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    );
}

#[derive(Serialize)]
enum Unit {
    First,
}

#[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
enum NewType {
    Name(String),
    Path(String),
}

#[derive(Debug, PartialEq, Serialize, Deserialize, Type)]
enum Fields {
    Tuple(u8, String),
    Struct { id: u8, name: String },
}

/// Assert the same as [`assert_same_encoding`], and that the little-endian encoding is `bytes`.
fn assert_bytes<E, T>(value: &E, tuples: &T, bytes: &[u8])
where
    E: Debug + PartialEq + Serialize + DeserializeOwned + Type,
    T: Serialize + Type,
{
    assert_same_encoding(value, tuples);

    let encoded = to_bytes(Context::new(LE, 0), value).unwrap();
    assert_eq!(encoded.bytes(), bytes);
}

/// Assert that a value with enum variants in it encodes to the same bytes as the tuples that these
/// variants stand for, and that it decodes from them.
///
/// The tuple that a variant stands for has two fields: the index of the variant and its data.
fn assert_same_encoding<E, T>(value: &E, tuples: &T)
where
    E: Debug + PartialEq + Serialize + DeserializeOwned + Type,
    T: Serialize + Type,
{
    assert_eq!(E::SIGNATURE, T::SIGNATURE);

    for endian in [LE, BE] {
        for position in 0..8 {
            let ctxt = Context::new(endian, position);
            let expected = to_bytes(ctxt, tuples).unwrap();
            let encoded = to_bytes(ctxt, value).unwrap();
            assert_eq!(encoded.bytes(), expected.bytes());

            let (decoded, len) = encoded.deserialize::<E>().unwrap();
            assert_eq!(&decoded, value);
            assert_eq!(len, encoded.len());
        }
    }
}

/// Assert that `value` doesn't serialize with `signature`, because that isn't its signature.
fn assert_mismatch<T>(signature: &str, value: &T)
where
    T: Serialize,
{
    let error = to_bytes_for_signature(Context::new(LE, 0), signature, value).unwrap_err();
    assert!(matches!(error, Error::SignatureMismatch(..)), "{error:?}");
}
