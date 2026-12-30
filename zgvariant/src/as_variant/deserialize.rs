use core::str;
use std::marker::PhantomData;

use serde::de::{Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

use crate::{Signature, Type, variant::Field};

/// A wrapper to deserialize a value to `T: Type + serde::Deserialize`.
///
/// When the type of a value is well-known, you may avoid the cost and complexity of wrapping to a
/// generic [`enum@crate::Variant`] and instead use this wrapper.
///
/// ```
/// # use zgvariant::{to_bytes, serialized::Context, as_variant::{Deserialize, Serialize}, LE};
/// #
/// # let ctxt = Context::new(LE, 0);
/// # let array = [0, 1, 2];
/// # let v = Serialize(&array);
/// # let encoded = to_bytes(ctxt, &v).unwrap();
/// let decoded: Deserialize<[u8; 3]> = encoded.deserialize().unwrap().0;
/// # assert_eq!(decoded.0, array);
/// ```
pub struct Deserialize<'de, T: Type + serde::Deserialize<'de>>(
    pub T,
    std::marker::PhantomData<&'de T>,
);

impl<'de, T: Type + serde::Deserialize<'de>> serde::Deserialize<'de> for Deserialize<'de, T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // `Variant`/`OwnedVariant` (and any other type whose signature is already `v`) deserialize
        // themselves from a variant, so the extra unwrapping below would expect a
        // variant-of-variant. Just delegate to their own `Deserialize` impl in that case.
        if T::SIGNATURE == &Signature::Variant {
            return Ok(Deserialize(T::deserialize(deserializer)?, PhantomData));
        }

        const FIELDS: &[&str] = &["signature", "value"];
        Ok(Deserialize(
            deserializer.deserialize_struct(
                "Variant",
                FIELDS,
                DeserializeValueVisitor(PhantomData),
            )?,
            PhantomData,
        ))
    }
}

struct DeserializeValueVisitor<T>(PhantomData<T>);

impl<'de, T: Type + serde::Deserialize<'de>> Visitor<'de> for DeserializeValueVisitor<T> {
    type Value = T;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("Variant")
    }

    fn visit_seq<V>(self, mut seq: V) -> Result<Self::Value, V::Error>
    where
        V: SeqAccess<'de>,
    {
        let sig: Signature = seq
            .next_element()?
            .ok_or_else(|| serde::de::Error::invalid_length(0, &self))?;
        check_signature::<T, _>(&sig)?;

        seq.next_element()?
            .ok_or_else(|| serde::de::Error::invalid_length(1, &self))
    }

    // `Serialize` writes a struct. The GVariant format hands it back as the sequence above, and a
    // self-describing format as a map, whose fields can come in any order.
    fn visit_map<V>(self, mut map: V) -> Result<Self::Value, V::Error>
    where
        V: MapAccess<'de>,
    {
        let mut seen_signature = false;
        let mut value = None;

        while let Some(field) = map.next_key()? {
            match field {
                Field::Signature => {
                    if seen_signature {
                        return Err(serde::de::Error::duplicate_field("signature"));
                    }
                    check_signature::<T, _>(&map.next_value()?)?;
                    seen_signature = true;
                }
                Field::Value => {
                    if value.is_some() {
                        return Err(serde::de::Error::duplicate_field("value"));
                    }
                    value = Some(map.next_value()?);
                }
                Field::Unknown => {
                    map.next_value::<IgnoredAny>()?;
                }
            }
        }

        if !seen_signature {
            return Err(serde::de::Error::missing_field("signature"));
        }
        value.ok_or_else(|| serde::de::Error::missing_field("value"))
    }
}

/// Check that the signature that came with a value is that of `T`.
fn check_signature<T, E>(signature: &Signature) -> Result<(), E>
where
    T: Type,
    E: serde::de::Error,
{
    if signature == T::SIGNATURE {
        return Ok(());
    }

    Err(E::invalid_value(
        serde::de::Unexpected::Str(&signature.to_string()),
        &format!("a value of signature `{}`", T::SIGNATURE).as_str(),
    ))
}

impl<'de, T: Type + serde::Deserialize<'de>> Type for Deserialize<'de, T> {
    const SIGNATURE: &'static Signature = &Signature::Variant;
}

/// Deserialize a value as a [`enum@crate::Variant`].
pub fn deserialize<'de, T, D>(deserializer: D) -> std::result::Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: serde::Deserialize<'de> + Type + 'de,
{
    use serde::Deserialize as _;

    Deserialize::deserialize(deserializer).map(|v| v.0)
}

/// Deserialize an optional value as a [`enum@crate::Variant`].
pub fn deserialize_optional<'de, T, D>(deserializer: D) -> std::result::Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: serde::Deserialize<'de> + Type + 'de,
{
    deserialize(deserializer).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::as_variant::Serialize;

    #[test]
    fn json_round_trip() {
        let json = serde_json::to_string(&Serialize(&42_u32)).unwrap();
        assert_eq!(json, r#"{"signature":"u","value":42}"#);
        assert_eq!(from_json::<u32>(&json).unwrap(), 42);

        // The two fields can come in any order.
        let json = r#"{"value":42,"signature":"u"}"#;
        assert_eq!(from_json::<u32>(json).unwrap(), 42);
    }

    #[test]
    fn reads_the_names_that_zvariant_4_wrote() {
        let json = r#"{"zvariant::Value::Signature":"u","zvariant::Value::Value":42}"#;
        assert_eq!(from_json::<u32>(json).unwrap(), 42);
    }

    #[test]
    fn invalid_json() {
        for (json, expected) in [
            // The signature is checked before the value, unless that comes first.
            (r#"{"signature":"s","value":"a"}"#, "signature `u`"),
            (r#"{"value":42,"signature":"s"}"#, "signature `u`"),
            (r#"{"value":42}"#, "missing field `signature`"),
            (r#"{"signature":"u"}"#, "missing field `value`"),
            // A field that comes twice is refused before it's read again.
            (
                r#"{"signature":"u","signature":"s","value":42}"#,
                "duplicate field `signature`",
            ),
            (
                r#"{"signature":"u","value":42,"value":"a"}"#,
                "duplicate field `value`",
            ),
        ] {
            let error = from_json::<u32>(json).unwrap_err().to_string();
            assert!(error.contains(expected), "{json}: {error}");
        }
    }

    fn from_json<T>(json: &str) -> serde_json::Result<T>
    where
        T: Type + serde::de::DeserializeOwned,
    {
        serde_json::from_str::<Deserialize<'_, T>>(json).map(|value| value.0)
    }
}
