#![cfg_attr(not(feature = "std"), no_std)]

//! Typed and dynamic bencode values can be decoded and encoded using `alloc`.
//! The default `std` feature also supports streaming to an I/O writer.

extern crate alloc;

mod bencode_value;
mod deserialize;
pub mod raw_value;
mod serialize;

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
