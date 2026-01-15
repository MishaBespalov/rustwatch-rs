use anyhow::Result;
use rmp_serde::{from_slice, to_vec};
use serde::{Serialize, de::DeserializeOwned};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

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

pub async fn read_frame<T, R>(reader: &mut R) -> Result<T>
where
    T: DeserializeOwned,
    R: Unpin + AsyncReadExt,
{
    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf).await?;
    let len = u32::from_be_bytes(len_buf);
    let mut buf = vec![0u8; len as usize];
    reader.read_exact(&mut buf).await?;
    let message: T = decode(buf)?;
    Ok(message)
}

pub async fn write_frame<T, W>(writer: &mut W, value: &T) -> Result<()>
where
    T: Serialize,
    W: AsyncWriteExt + Unpin,
{
    let message = encode(value)?;
    writer.write_all(&message).await?;
    Ok(())
}
