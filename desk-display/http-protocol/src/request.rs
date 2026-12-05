use core::ops::Range;
use core::str;

use embedded_io_async::Read as AsyncRead;
use heapless::Vec;

pub const MAX_REQUEST: usize = 1536;
pub const MAX_HEADER: usize = 1024;
pub const MAX_BODY: usize = 512;

pub struct HttpRequest {
    buffer: Vec<u8, MAX_REQUEST>,
    header_range: Range<usize>,
    body_range: Range<usize>,
    method_range: Range<usize>,
    path_range: Range<usize>,
}

impl HttpRequest {
    pub fn method(&self) -> &str {
        str::from_utf8(&self.buffer[self.method_range.clone()])
            .expect("request line was validated during parsing")
    }

    pub fn path(&self) -> &str {
        str::from_utf8(&self.buffer[self.path_range.clone()])
            .expect("request line was validated during parsing")
    }

    pub fn headers(&self) -> &str {
        str::from_utf8(&self.buffer[self.header_range.clone()])
            .expect("headers were validated during parsing")
    }

    pub fn body(&self) -> &[u8] {
        &self.buffer[self.body_range.clone()]
    }
}

pub async fn read_request<S>(socket: &mut S) -> Result<Option<HttpRequest>, S::Error>
where
    S: AsyncRead,
{
    let mut buffer = Vec::<u8, MAX_REQUEST>::new();

    let Some((header_end, content_length)) = read_headers(socket, &mut buffer).await? else {
        return Ok(None);
    };

    let total_length = header_end + content_length;

    if !read_body(socket, &mut buffer, total_length).await? {
        return Ok(None);
    }

    let Some((method_range, path_range)) = parse_request_line(&buffer, header_end) else {
        return Ok(None);
    };

    Ok(Some(HttpRequest {
        buffer,
        header_range: 0..header_end - 4,
        body_range: header_end..total_length,
        method_range,
        path_range,
    }))
}

async fn read_headers<S>(
    socket: &mut S,
    buffer: &mut Vec<u8, MAX_REQUEST>,
) -> Result<Option<(usize, usize)>, S::Error>
where
    S: AsyncRead,
{
    loop {
        if buffer.len() == MAX_REQUEST {
            return Ok(None);
        }

        let remaining = MAX_REQUEST - buffer.len();
        let mut temp = [0u8; 128];
        let read_len = remaining.min(temp.len());

        let n = socket.read(&mut temp[..read_len]).await?;

        if n == 0 || buffer.extend_from_slice(&temp[..n]).is_err() {
            return Ok(None);
        }

        let Some(end) = find_bytes(buffer.as_slice(), b"\r\n\r\n") else {
            if buffer.len() > MAX_HEADER {
                return Ok(None);
            }
            continue;
        };

        let header_end = end + 4;

        if header_end > MAX_HEADER {
            return Ok(None);
        }

        let Ok(headers) = str::from_utf8(&buffer[..end]) else {
            return Ok(None);
        };

        let Some(content_length) = parse_content_length(headers) else {
            return Ok(None);
        };

        if header_end + content_length > MAX_REQUEST {
            return Ok(None);
        }

        return Ok(Some((header_end, content_length)));
    }
}

fn parse_content_length(headers: &str) -> Option<usize> {
    let mut content_length = None;

    for line in headers.split("\r\n").skip(1) {
        let (name, value) = line.split_once(':')?;

        if name.eq_ignore_ascii_case("content-length") {
            if content_length.is_some() {
                return None;
            }

            content_length = Some(value.trim().parse::<usize>().ok()?);
        }

        if name.eq_ignore_ascii_case("transfer-encoding") {
            return None;
        }
    }

    let content_length = content_length.unwrap_or(0);

    if content_length > MAX_BODY {
        return None;
    }

    Some(content_length)
}

async fn read_body<S>(
    socket: &mut S,
    buffer: &mut Vec<u8, MAX_REQUEST>,
    total_length: usize,
) -> Result<bool, S::Error>
where
    S: AsyncRead,
{
    while buffer.len() < total_length {
        let remaining = total_length - buffer.len();
        let mut temp = [0u8; MAX_BODY];

        let n = socket.read(&mut temp[..remaining]).await?;

        if n == 0 || buffer.extend_from_slice(&temp[..n]).is_err() {
            return Ok(false);
        }
    }

    Ok(true)
}

fn parse_request_line(buffer: &[u8], header_end: usize) -> Option<(Range<usize>, Range<usize>)> {
    let request_line_end = find_bytes(&buffer[..header_end], b"\r\n")?;

    let request_line = str::from_utf8(&buffer[..request_line_end]).ok()?;
    let mut parts = request_line.split_ascii_whitespace();

    let method = parts.next()?;
    let path = parts.next()?;
    let version = parts.next()?;

    if parts.next().is_some()
        || !(version == "HTTP/1.0" || version == "HTTP/1.1")
        || !path.starts_with('/')
    {
        return None;
    }

    let method_start = method.as_ptr() as usize - buffer.as_ptr() as usize;
    let path_start = path.as_ptr() as usize - buffer.as_ptr() as usize;

    Some((
        method_start..method_start + method.len(),
        path_start..path_start + path.len(),
    ))
}

fn find_bytes(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use core::convert::Infallible;

    use embedded_io_async::{ErrorType, Read};
    use futures::executor::block_on;
    use heapless::Vec;

    use super::{HttpRequest, MAX_BODY, MAX_HEADER, MAX_REQUEST, read_request};

    struct FakeReader<'a> {
        input: &'a [u8],
        position: usize,
        chunk_size: usize,
    }

    impl ErrorType for FakeReader<'_> {
        type Error = Infallible;
    }

    impl Read for FakeReader<'_> {
        async fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Self::Error> {
            let remaining = self.input.len() - self.position;
            let count = buffer.len().min(self.chunk_size).min(remaining);
            buffer[..count].copy_from_slice(&self.input[self.position..self.position + count]);
            self.position += count;
            Ok(count)
        }
    }

    fn parse(input: &[u8], chunk_size: usize) -> Option<HttpRequest> {
        let mut reader = FakeReader {
            input,
            position: 0,
            chunk_size,
        };
        block_on(read_request(&mut reader)).unwrap()
    }

    #[test]
    fn parses_complete_and_fragmented_requests() {
        let input = b"POST /save HTTP/1.1\r\nHost: localhost\r\nContent-Length: 3\r\n\r\nabc";

        for chunk_size in [input.len(), 2] {
            let request = parse(input, chunk_size).unwrap();
            assert_eq!(request.method(), "POST");
            assert_eq!(request.path(), "/save");
            assert!(request.headers().contains("Host: localhost"));
            assert_eq!(request.body(), b"abc");
        }
    }

    #[test]
    fn rejects_malformed_request_lines_and_headers() {
        let requests: [&[u8]; 2] = [
            b"not-a-request\r\nContent-Length: 0\r\n\r\n",
            b"GET / HTTP/1.1\r\nMissingColon\r\n\r\n",
        ];

        for input in requests {
            assert!(parse(input, 3).is_none());
        }
    }

    #[test]
    fn rejects_duplicate_or_invalid_content_length_and_transfer_encoding() {
        let requests: [&[u8]; 3] = [
            b"POST / HTTP/1.1\r\nContent-Length: 0\r\nContent-Length: 0\r\n\r\n",
            b"POST / HTTP/1.1\r\nContent-Length: invalid\r\n\r\n",
            b"POST / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n",
        ];

        for input in requests {
            assert!(parse(input, 4).is_none());
        }
    }

    #[test]
    fn rejects_incomplete_bodies_and_bodies_over_the_limit() {
        assert!(parse(b"POST / HTTP/1.1\r\nContent-Length: 4\r\n\r\nabc", 2).is_none());

        let too_large = b"POST / HTTP/1.1\r\nContent-Length: 513\r\n\r\n";
        assert!(parse(too_large, too_large.len()).is_none());
    }

    #[test]
    fn accepts_the_maximum_request_size_and_rejects_oversized_headers() {
        let prefix = b"POST / HTTP/1.1\r\nContent-Length: 512\r\nX:";
        let padding_len = MAX_HEADER - prefix.len() - 4;
        let mut input = Vec::<u8, MAX_REQUEST>::new();
        input.extend_from_slice(prefix).unwrap();
        input.extend_from_slice(&[b'x'; MAX_HEADER]).unwrap();
        input.truncate(prefix.len() + padding_len);
        input.extend_from_slice(b"\r\n\r\n").unwrap();
        input.extend_from_slice(&[b'b'; MAX_BODY]).unwrap();

        let request = parse(input.as_slice(), 64).unwrap();
        assert_eq!(request.body().len(), MAX_BODY);
        assert_eq!(input.len(), MAX_REQUEST);

        let mut oversized_header = Vec::<u8, MAX_REQUEST>::new();
        oversized_header
            .extend_from_slice(b"GET / HTTP/1.1\r\nX:")
            .unwrap();
        oversized_header
            .extend_from_slice(&[b'x'; MAX_HEADER])
            .unwrap();
        oversized_header.extend_from_slice(b"\r\n\r\n").unwrap();

        assert!(parse(oversized_header.as_slice(), 128).is_none());
    }

    #[test]
    fn accepts_headers_at_the_limit_and_rejects_one_byte_over() {
        fn request_with_header_size(size: usize) -> Vec<u8, MAX_REQUEST> {
            let prefix = b"GET / HTTP/1.1\r\nX: ";
            let suffix = b"\r\n\r\n";
            let padding_len = size - prefix.len() - suffix.len();
            let mut input = Vec::<u8, MAX_REQUEST>::new();
            input.extend_from_slice(prefix).unwrap();
            input.extend_from_slice(&[b'x'; MAX_HEADER]).unwrap();
            input.truncate(prefix.len() + padding_len);
            input.extend_from_slice(suffix).unwrap();
            input
        }

        let at_limit = request_with_header_size(MAX_HEADER);
        assert!(parse(at_limit.as_slice(), 64).is_some());

        let one_byte_over = request_with_header_size(MAX_HEADER + 1);
        assert!(parse(one_byte_over.as_slice(), 64).is_none());
    }

    #[test]
    fn rejects_a_request_without_headers_within_the_total_limit() {
        let input = [b'x'; MAX_REQUEST];
        assert!(parse(&input, MAX_REQUEST).is_none());
    }
}
