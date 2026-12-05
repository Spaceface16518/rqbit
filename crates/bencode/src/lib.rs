#![cfg_attr(not(feature = "std"), no_std)]

//! With default features disabled, typed Serde deserialization requires only `alloc`.
//! Dynamic values and the streaming encoder are available with `std`.

extern crate alloc;

#[cfg(feature = "std")]
mod bencode_value;
mod deserialize;
pub mod raw_value;
#[cfg(feature = "std")]
mod serialize;

#[cfg(feature = "std")]
pub use bencode_value::*;
pub use deserialize::{
    BencodeDeserializer, DEFAULT_MAX_DEPTH, Error as DeserializeError,
    ErrorWithContext as DeserializeErrorWithContext, WithRawBytes, from_bytes,
    from_bytes_with_rest,
};
#[cfg(feature = "std")]
pub use serialize::{Error as SerializeError, bencode_serialize_to_writer};

pub use buffers::{ByteBuf, ByteBufOwned};
