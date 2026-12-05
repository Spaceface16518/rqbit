#![cfg_attr(not(feature = "std"), no_std)]

//! With default features disabled, typed decoding and encoding into a byte vector use `alloc`.
//! Dynamic values and streaming to an I/O writer are available with `std`.

extern crate alloc;

#[cfg(feature = "std")]
mod bencode_value;
mod deserialize;
pub mod raw_value;
mod serialize;

#[cfg(feature = "std")]
pub use bencode_value::*;
pub use deserialize::{
    BencodeDeserializer, DEFAULT_MAX_DEPTH, Error as DeserializeError,
    ErrorWithContext as DeserializeErrorWithContext, WithRawBytes, from_bytes,
    from_bytes_with_rest,
};
#[cfg(feature = "std")]
pub use serialize::bencode_serialize_to_writer;
pub use serialize::{Error as SerializeError, bencode_serialize_to_vec};

pub use buffers::{ByteBuf, ByteBufOwned};
