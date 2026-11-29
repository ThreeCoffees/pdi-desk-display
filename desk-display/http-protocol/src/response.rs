use core::fmt::Write as _;
use embedded_io_async::Write as AsyncWrite;

pub async fn send_response<S, B>(
    socket: &mut S,
    status: &str,
    content_type: &str,
    body: B,
) -> Result<(), S::Error>
where
    S: AsyncWrite,
    B: AsRef<[u8]>,
{
    let body = body.as_ref();

    let mut header = heapless::String::<192>::new();

    let _ = write!(
        &mut header,
        "HTTP/1.1 {}\r\n\
         Content-Type: {}\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\
         Cache-Control: no-store\r\n\
         \r\n",
        status,
        content_type,
        body.len(),
    );

    socket.write_all(header.as_bytes()).await?;
    socket.write_all(body).await?;
    socket.flush().await?;

    Ok(())
}

pub async fn send_redirect<S>(socket: &mut S) -> Result<(), S::Error>
where
    S: AsyncWrite,
{
    socket
        .write_all(
            b"HTTP/1.1 303 See Other\r\n\
          Location: /\r\n\
          Content-Length: 0\r\n\
          Cache-Control: no-store\r\n\
          Connection: close\r\n\
          \r\n",
        )
        .await?;

    socket.flush().await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use core::convert::Infallible;

    use embedded_io_async::{ErrorType, Write};
    use futures::executor::block_on;
    use heapless::Vec;

    use super::{send_redirect, send_response};

    struct FakeWriter {
        output: Vec<u8, 512>,
        max_write: usize,
        flush_count: usize,
    }

    impl FakeWriter {
        fn new(max_write: usize) -> Self {
            Self {
                output: Vec::new(),
                max_write,
                flush_count: 0,
            }
        }
    }

    impl ErrorType for FakeWriter {
        type Error = Infallible;
    }

    impl Write for FakeWriter {
        async fn write(&mut self, buffer: &[u8]) -> Result<usize, Self::Error> {
            let count = buffer.len().min(self.max_write);
            self.output.extend_from_slice(&buffer[..count]).unwrap();
            Ok(count)
        }

        async fn flush(&mut self) -> Result<(), Self::Error> {
            self.flush_count += 1;
            Ok(())
        }
    }

    #[test]
    fn writes_response_headers_and_body_across_partial_writes() {
        let mut writer = FakeWriter::new(5);
        block_on(send_response(&mut writer, "200 OK", "text/plain", "hello")).unwrap();

        assert_eq!(
            writer.output.as_slice(),
            b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 5\r\nConnection: close\r\nCache-Control: no-store\r\n\r\nhello"
        );
        assert_eq!(writer.flush_count, 1);
    }

    #[test]
    fn writes_redirect_headers_and_flushes() {
        let mut writer = FakeWriter::new(7);
        block_on(send_redirect(&mut writer)).unwrap();

        assert_eq!(
            writer.output.as_slice(),
            b"HTTP/1.1 303 See Other\r\nLocation: /\r\nContent-Length: 0\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
        );
        assert_eq!(writer.flush_count, 1);
    }
}
