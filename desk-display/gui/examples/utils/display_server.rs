use std::{
    io::{self, BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
};

use framebuffer::DoubleBuffer;
use futures::executor::block_on;

const DISPLAY_ADDRESS: &str = "127.0.0.1:8081";

pub fn serve(double_buffer: &DoubleBuffer) -> io::Result<()> {
    let listener = TcpListener::bind(DISPLAY_ADDRESS)?;
    println!("Display available at http://{DISPLAY_ADDRESS}/display");

    for connection in listener.incoming() {
        match connection {
            Ok(stream) => {
                if let Err(error) = handle_connection(stream, double_buffer) {
                    eprintln!("Could not serve display request: {error}");
                }
            }
            Err(error) => eprintln!("Could not accept display connection: {error}"),
        }
    }

    Ok(())
}

fn handle_connection(mut stream: TcpStream, double_buffer: &DoubleBuffer) -> io::Result<()> {
    let request_line = {
        let mut reader = BufReader::new(&mut stream);
        let mut request_line = String::new();
        reader.read_line(&mut request_line)?;
        request_line
    };

    let mut request_parts = request_line.split_whitespace();
    if request_parts.next() != Some("GET") || request_parts.next() != Some("/display") {
        let body = b"Not Found";
        write!(
            stream,
            "HTTP/1.1 404 Not Found\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )?;
        return stream.write_all(body);
    }

    let front_buffer = block_on(double_buffer.read_front());
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        front_buffer.as_bytes().len()
    )?;
    stream.write_all(front_buffer.as_bytes())
}
