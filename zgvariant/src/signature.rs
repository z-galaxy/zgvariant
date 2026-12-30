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
