#![cfg_attr(not(feature = "std"), no_std)]

//! Serde bencode with borrowed input and raw encoded values. With `std` disabled,
//! dictionaries use `alloc::collections::BTreeMap` and [`bencode_serialize_to_vec`]
//! appends encoded bytes to a caller-provided vector.
extern crate alloc;

#[cfg(all(test, not(feature = "std")))]
extern crate std;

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
