use heapless::Vec;

pub fn get_form_value<'a>(body: &[u8], key: &str, output: &'a mut Vec<u8, 128>) -> Option<&'a str> {
    output.clear();

    for pair in body.split(|&b| b == b'&') {
        let Some(eq) = pair.iter().position(|&b| b == b'=') else {
            continue;
        };

        if &pair[..eq] != key.as_bytes() {
            continue;
        }

        if !decode_form_component(&pair[eq + 1..], output) {
            return None;
        }

        return str::from_utf8(output).ok();
    }

    None
}

fn decode_form_component(input: &[u8], output: &mut Vec<u8, 128>) -> bool {
    let mut i = 0;

    while i < input.len() {
        let byte = match input[i] {
            b'+' => {
                i += 1;
                b' '
            }

            b'%' => {
                if i + 2 >= input.len() {
                    return false;
                }

                let Some(high) = hex_digit(input[i + 1]) else {
                    return false;
                };

                let Some(low) = hex_digit(input[i + 2]) else {
                    return false;
                };

                i += 3;
                (high << 4) | low
            }

            b => {
                i += 1;
                b
            }
        };

        if output.push(byte).is_err() {
            return false;
        }
    }

    true
}

fn hex_digit(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn is_urlencoded_form(headers: &str) -> bool {
    headers.lines().skip(1).any(|line| {
        let Some((name, value)) = line.split_once(':') else {
            return false;
        };

        name.eq_ignore_ascii_case("content-type")
            && value.trim().split(';').next().is_some_and(|value| {
                value.eq_ignore_ascii_case("application/x-www-form-urlencoded")
            })
    })
}

#[cfg(test)]
mod tests {
    use heapless::Vec;

    use super::{get_form_value, is_urlencoded_form};

    #[test]
    fn decodes_plus_and_percent_escapes() {
        let mut output = Vec::<u8, 128>::new();
        assert_eq!(
            get_form_value(b"field=hello+world%2Byes", "field", &mut output),
            Some("hello world+yes")
        );
    }

    #[test]
    fn rejects_malformed_escapes_invalid_utf8_and_overflow() {
        let mut output = Vec::<u8, 128>::new();

        for body in [b"field=%".as_slice(), b"field=%G0", b"field=%FF"] {
            assert_eq!(get_form_value(body, "field", &mut output), None);
        }

        let mut body = Vec::<u8, 256>::new();
        body.extend_from_slice(b"field=").unwrap();
        body.extend_from_slice(&[b'x'; 129]).unwrap();
        assert_eq!(get_form_value(&body, "field", &mut output), None);
    }

    #[test]
    fn first_duplicate_key_is_used_and_missing_keys_return_none() {
        let mut output = Vec::<u8, 128>::new();
        assert_eq!(
            get_form_value(b"field=first&field=second", "field", &mut output),
            Some("first")
        );
        assert_eq!(get_form_value(b"other=value", "field", &mut output), None);
    }

    #[test]
    fn recognizes_urlencoded_content_type_case_and_parameters() {
        assert!(is_urlencoded_form(
            "POST / HTTP/1.1\r\ncOnTeNt-TyPe: Application/X-Www-Form-Urlencoded; charset=UTF-8\r\n"
        ));
        assert!(!is_urlencoded_form(
            "POST / HTTP/1.1\r\nContent-Type: application/json\r\n"
        ));
    }
}
