use anyhow::Result;
use rmp_serde::{from_slice, to_vec};
use serde::{Serialize, de::DeserializeOwned};

pub fn encode<T>(value: &T) -> Result<Vec<u8>>
where
    T: Serialize,
{
    let payload = to_vec(value)?;
    let length = (payload.len() as u32).to_be_bytes();
    let mut bytes = Vec::with_capacity(4 + payload.len());
    bytes.extend_from_slice(&length);
    bytes.extend_from_slice(&payload);
    Ok(bytes)
}

pub fn decode<T>(bytes: Vec<u8>) -> Result<T>
where
    T: DeserializeOwned,
{
    Ok(from_slice(&bytes)?)
}
