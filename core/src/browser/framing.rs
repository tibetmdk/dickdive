//! Native messaging framing: a little-endian u32 length on x86 and ARM, then JSON.

use std::io;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

const MAX_MESSAGE_BYTES: usize = 64 * 1024 * 1024;

/// Reads one message, or `None` once the browser closes the pipe.
pub async fn read(input: &mut (impl AsyncRead + Unpin)) -> io::Result<Option<Vec<u8>>> {
    let length = match input.read_u32_le().await {
        Ok(length) => length as usize,
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(error) => return Err(error),
    };
    if length > MAX_MESSAGE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "message too large",
        ));
    }
    let mut message = vec![0; length];
    input.read_exact(&mut message).await?;
    Ok(Some(message))
}

pub async fn write(output: &mut (impl AsyncWrite + Unpin), message: &[u8]) -> io::Result<()> {
    let length = u32::try_from(message.len()).map_err(io::Error::other)?;
    output.write_u32_le(length).await?;
    output.write_all(message).await?;
    output.flush().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn round_trips_a_message() {
        let mut buffer = Vec::new();
        write(&mut buffer, "{\"ad\":\"ığüş\"}".as_bytes())
            .await
            .unwrap();

        let mut input = buffer.as_slice();
        assert_eq!(
            read(&mut input).await.unwrap().unwrap(),
            "{\"ad\":\"ığüş\"}".as_bytes()
        );
        assert!(read(&mut input).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn rejects_an_oversized_length() {
        assert!(read(&mut [0xff; 4].as_slice()).await.is_err());
    }
}
