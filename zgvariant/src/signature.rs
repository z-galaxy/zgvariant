use serde::de;

use crate::{Basic, Type};

pub use zbus_utils::signature::*;

impl From<Error> for crate::Error {
    fn from(e: Error) -> Self {
        crate::Error::SignatureParse(e)
    }
}

impl Type for Signature {
    const SIGNATURE: &'static Signature = &Signature::Signature;
}

impl Basic for Signature {
    const SIGNATURE_CHAR: char = 'g';
    const SIGNATURE_STR: &'static str = "g";
}

impl From<Signature> for crate::Variant<'static> {
    fn from(value: Signature) -> Self {
        crate::Variant::Signature(value)
    }
}

/// The signature in `bytes` as a static one, if it's a single type code, such as `s` or `v`.
///
/// Most variants have such a signature. Looking it up takes much less time than parsing it with
/// [`Signature::from_bytes`].
pub(crate) const fn static_signature(bytes: &[u8]) -> Option<&'static Signature> {
    let [code] = bytes else {
        return None;
    };
    let signature = match code {
        b'y' => &Signature::U8,
        b'b' => &Signature::Bool,
        b'n' => &Signature::I16,
        b'q' => &Signature::U16,
        b'i' => &Signature::I32,
        b'u' => &Signature::U32,
        b'x' => &Signature::I64,
        b't' => &Signature::U64,
        b'd' => &Signature::F64,
        b's' => &Signature::Str,
        b'g' => &Signature::Signature,
        b'o' => &Signature::ObjectPath,
        b'v' => &Signature::Variant,
        _ => return None,
    };

    Some(signature)
}

/// Parse the signature of the value in a variant, which must describe exactly one type.
///
/// [`Signature::from_bytes`] treats an empty signature as [`Signature::Unit`] and several types as
/// the fields of a structure.
pub(crate) fn variant_signature(bytes: &[u8]) -> crate::Result<Signature> {
    if bytes.len() > MAX_VARIANT_SIGNATURE_LEN {
        return Err(de::Error::invalid_length(
            bytes.len(),
            &"a signature of at most 255 bytes",
        ));
    }

    let signature = Signature::from_bytes(bytes)?;
    // The string of a structure has parentheses, which `bytes` lack if they hold several types.
    if bytes.is_empty() || signature.string_len() != bytes.len() {
        return Err(Error::InvalidSignature.into());
    }

    Ok(signature)
}

/// The limit that the D-Bus specification has for every signature.
///
/// The GVariant specification has none. But each value in an array takes time for each type in its
/// signature, even if the value is an empty array itself, which takes a few bytes at most. So with
/// a long signature, a variant of 1 MB could take minutes to decode.
const MAX_VARIANT_SIGNATURE_LEN: usize = 255;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_signatures_are_those_that_the_parser_gives() {
        for code in 0..=u8::MAX {
            // We don't support file descriptors.
            let parsed = Signature::from_bytes(&[code]).ok().filter(|_| code != b'h');
            assert_eq!(static_signature(&[code]), parsed.as_ref(), "{code:#x}");
        }

        for signature in ["", "as", "ss", "(s)", "ms"] {
            assert_eq!(static_signature(signature.as_bytes()), None, "{signature}");
        }
    }
}
