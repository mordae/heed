use std::borrow::Cow;
use std::marker::PhantomData;
use std::mem::size_of;

use byteorder::{ByteOrder, ReadBytesExt};
use heed_traits::{BoxedError, BytesDecode, BytesEncode};

/// Encodable version of [`u8`].
pub struct U8;

impl BytesEncode<'_> for U8 {
    type EItem = u8;

    fn bytes_encode(item: &Self::EItem) -> Result<Cow<'_, [u8]>, BoxedError> {
        Ok(Cow::from([*item].to_vec()))
    }
}

impl BytesDecode<'_> for U8 {
    type DItem = u8;

    fn bytes_decode(mut bytes: &'_ [u8]) -> Result<Self::DItem, BoxedError> {
        bytes.read_u8().map_err(Into::into)
    }
}

/// Encodable version of [`i8`].
pub struct I8;

impl BytesEncode<'_> for I8 {
    type EItem = i8;

    fn bytes_encode(item: &Self::EItem) -> Result<Cow<'_, [u8]>, BoxedError> {
        Ok(Cow::from([*item as u8].to_vec()))
    }
}

impl BytesDecode<'_> for I8 {
    type DItem = i8;

    fn bytes_decode(mut bytes: &'_ [u8]) -> Result<Self::DItem, BoxedError> {
        bytes.read_i8().map_err(Into::into)
    }
}

/// Returns whether `O` orders bytes the same way as the host platform.
fn is_native_endian<O: ByteOrder>() -> bool {
    O::read_u32(&[0x01, 0x02, 0x03, 0x04]) == u32::from_ne_bytes([0x01, 0x02, 0x03, 0x04])
}

macro_rules! define_type {
    ($name:ident, $native:ident, $read_method:ident, $write_method:ident) => {
        #[doc = "Encodable version of [`"]
        #[doc = stringify!($native)]
        #[doc = "`]."]

        pub struct $name<O>(PhantomData<O>);

        impl<O: ByteOrder> BytesEncode<'_> for $name<O> {
            type EItem = $native;

            fn bytes_encode(item: &Self::EItem) -> Result<Cow<'_, [u8]>, BoxedError> {
                let mut buf = vec![0; size_of::<Self::EItem>()];
                O::$write_method(&mut buf, *item);
                Ok(Cow::from(buf))
            }
        }

        impl<O: ByteOrder> BytesDecode<'_> for $name<O> {
            type DItem = $native;

            fn bytes_decode(mut bytes: &'_ [u8]) -> Result<Self::DItem, BoxedError> {
                bytes.$read_method::<O>().map_err(Into::into)
            }

            fn bytes_decode_many(
                bytes: &'_ [u8],
                item_size: usize,
            ) -> Result<Vec<Self::DItem>, BoxedError> {
                if is_native_endian::<O>() {
                    // The in-memory representation of a native-endian integer
                    // matches its encoded bytes exactly, so the whole run can be
                    // copied into the buffer in one go and reinterpreted.
                    assert_eq!(item_size, size_of::<$native>());
                    let count = bytes.len() / item_size;
                    let mut out: Vec<$native> = Vec::with_capacity(count);
                    unsafe {
                        // SAFETY: `out` was allocated with room for `count`
                        // elements, and `count * item_size` bytes are copied
                        // into it below, which equals
                        // `size_of::<$native>() * count`.
                        std::ptr::copy_nonoverlapping(
                            bytes.as_ptr(),
                            out.as_mut_ptr().cast::<u8>(),
                            count * item_size,
                        );
                        // SAFETY: all `count` elements were initialized by the
                        // copy above.
                        out.set_len(count);
                    }
                    Ok(out)
                } else {
                    let mut out = Vec::with_capacity(bytes.len() / item_size);
                    for chunk in bytes.chunks_exact(item_size) {
                        out.push(Self::bytes_decode(chunk)?);
                    }
                    Ok(out)
                }
            }
        }
    };
}

define_type!(U16, u16, read_u16, write_u16);
define_type!(U32, u32, read_u32, write_u32);
define_type!(U64, u64, read_u64, write_u64);
define_type!(U128, u128, read_u128, write_u128);
define_type!(I16, i16, read_i16, write_i16);
define_type!(I32, i32, read_i32, write_i32);
define_type!(I64, i64, read_i64, write_i64);
define_type!(I128, i128, read_i128, write_i128);
