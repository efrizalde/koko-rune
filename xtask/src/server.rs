//! Seeded fake kokod server: HTTP `POST /session` + WebSocket
//! JSON-RPC on 127.0.0.1, ported 1:1 from `fakedaemon.py`
//! including its fail-closed framing/header validation: a
//! broken client stack must read as broken in the capture log,
//! never capture a healthy-looking scene.

use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

use base64::Engine as _;
use serde_json::{Value, json};
use sha1::{Digest as _, Sha1};

use crate::parity::Error;
use crate::seed::{self, Profile};
use crate::seed_r5;

const WS_GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const MAX_WS_PAYLOAD: u64 = 16 * 1024 * 1024;

fn log(msg: &str) {
    println!("{msg}");
    report("stdout flush", std::io::stdout().flush());
}

/// Best-effort socket/stdout writes on teardown paths: the
/// peer may already be gone, but a failed write is logged,
/// never silently dropped (capture log must show breakage).
fn report(what: &str, result: std::io::Result<()>) {
    if let Err(e) = result {
        eprintln!("{what} failed: {e}");
    }
}

pub fn fakedaemon(args: &[String]) -> Result<(), Error> {
    // Extra args used to be ignored (a mistyped profile landed
    // in argv[3] and the default seed served silently), a
    // non-numeric port tracebacked, and port 0 bound an
    // ephemeral port while the log claimed 127.0.0.1:0 -- the
    // app then never connected and the capture hung.
    if args.len() > 2 {
        return Err("usage: xtask fakedaemon [port] [profile]".into());
    }
    let port_text = args.first().map_or("44173", String::as_str);
    let port: u16 = port_text
        .parse()
        .ok()
        .filter(|p| *p >= 1 && port_text.bytes().all(|b| b.is_ascii_digit()))
        .ok_or_else(|| format!("bad port {port_text:?} (want 1-65535)"))?;
    let profile_name = args.get(1).map_or("full", String::as_str);
    let profile = Profile::parse(profile_name).ok_or_else(|| {
        format!(
            "unknown profile {profile_name:?} (want one of full, sidebar, composer, r4, r5, v052)"
        )
    })?;
    let server = TcpListener::bind(("127.0.0.1", port))
        .map_err(|e| format!("cannot bind 127.0.0.1:{port}: {e}"))?;
    log(&format!(
        "fakedaemon listening on 127.0.0.1:{port} profile={}",
        profile.name()
    ));
    for conn in server.incoming() {
        match conn {
            Ok(stream) => {
                std::thread::spawn(move || handle(stream, profile));
            }
            Err(e) => log(&format!("accept ended: {e}")),
        }
    }
    Ok(())
}

fn read_exact(conn: &mut TcpStream, buf: &mut Vec<u8>, n: usize) -> std::io::Result<Vec<u8>> {
    while buf.len() < n {
        let mut chunk = [0u8; 65536];
        let read = conn.read(&mut chunk)?;
        if read == 0 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::ConnectionAborted,
                "closed",
            ));
        }
        buf.extend_from_slice(&chunk[..read]);
    }
    Ok(buf.drain(..n).collect())
}

fn ws_send(conn: &mut TcpStream, opcode: u8, payload: &[u8]) -> std::io::Result<()> {
    let mut head = vec![0x80 | opcode];
    if payload.len() < 126 {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "length checked < 126 above"
        )]
        head.push(payload.len() as u8);
    } else if payload.len() <= 0xFFFF {
        head.push(126);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "length checked <= 0xFFFF above"
        )]
        head.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    } else {
        head.push(127);
        head.extend_from_slice(&(payload.len() as u64).to_be_bytes());
    }
    conn.write_all(&head)?;
    conn.write_all(payload)
}

/// Duplicate object keys anywhere in the text (Python's
/// `object_pairs_hook` check). Input is already known-valid
/// JSON; this only tracks key sets per object nesting level.
fn has_dup_keys(text: &str) -> bool {
    #[derive(Debug)]
    enum Frame {
        Object(HashSet<String>, bool), // keys, expecting a key
        Array,
    }
    let bytes = text.as_bytes();
    let mut stack: Vec<Frame> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                stack.push(Frame::Object(HashSet::new(), true));
                i += 1;
            }
            b'[' => {
                stack.push(Frame::Array);
                i += 1;
            }
            b'}' | b']' => {
                stack.pop();
                i += 1;
            }
            b',' => {
                if let Some(Frame::Object(_, expecting)) = stack.last_mut() {
                    *expecting = true;
                }
                i += 1;
            }
            b'"' => {
                // Scan the string, decoding escapes so keys
                // compare by value, not spelling.
                let mut key = String::new();
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' && i + 1 < bytes.len() {
                        let esc = bytes[i + 1];
                        if esc == b'u' && i + 5 < bytes.len() {
                            if let Ok(n) = u32::from_str_radix(&text[i + 2..i + 6], 16)
                                && let Some(c) = char::from_u32(n)
                            {
                                key.push(c);
                            }
                            i += 6;
                        } else {
                            key.push(match esc {
                                b'n' => '\n',
                                b't' => '\t',
                                b'r' => '\r',
                                b'b' => '\u{8}',
                                b'f' => '\u{c}',
                                other => other as char,
                            });
                            i += 2;
                        }
                    } else {
                        // Copy one UTF-8 char verbatim.
                        let ch_len = text[i..].chars().next().map_or(1, char::len_utf8);
                        key.push_str(&text[i..i + ch_len]);
                        i += ch_len;
                    }
                }
                i += 1; // closing quote
                if let Some(Frame::Object(keys, expecting)) = stack.last_mut()
                    && *expecting
                {
                    if !keys.insert(key) {
                        return true;
                    }
                    *expecting = false;
                }
            }
            _ => i += 1,
        }
    }
    false
}

enum WsFlow {
    Continue,
    Close,
}

/// One RPC text message -> reply frames (the reply, plus a
/// `terminal.output` replay after `terminals.subscribe` on
/// the r5 profile: v1 paints the terminal from that
/// notification, never from the subscribe result).
fn rpc_reply(text: &[u8], profile: Profile) -> Vec<Vec<u8>> {
    let parsed = std::str::from_utf8(text)
        .map_err(|e| e.to_string())
        .and_then(|s| {
            if has_dup_keys(s) {
                Err("duplicate key".to_owned())
            } else {
                serde_json::from_str::<Value>(s).map_err(|e| e.to_string())
            }
        });
    let req = match parsed {
        Ok(req) => req,
        Err(e) => {
            log(&format!("rpc parse error: {e}"));
            return vec![
                json!({"jsonrpc": "2.0", "id": null,
                          "error": {"code": -32700, "message": "parse error"}})
                .to_string()
                .into_bytes(),
            ];
        }
    };
    let valid = req.is_object()
        && req["method"].is_string()
        && req.get("params").is_none_or(Value::is_object);
    if !valid {
        log(&format!("rpc invalid request: {req}"));
        return vec![
            json!({"jsonrpc": "2.0", "id": req.get("id").cloned().unwrap_or(Value::Null),
                      "error": {"code": -32600, "message": "invalid request"}})
            .to_string()
            .into_bytes(),
        ];
    }
    let method = req["method"].as_str().unwrap_or_default();
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
    log(&format!("rpc {method} params={params}"));
    match req.get("id") {
        Some(id) => {
            let mut frames = vec![
                json!({"jsonrpc": "2.0", "id": id,
                           "result": seed::result(method, &params, profile)})
                .to_string()
                .into_bytes(),
            ];
            if profile == Profile::R5 && method == "terminals.subscribe" {
                frames.push(seed_r5::terminal_output_frame());
            }
            frames
        }
        None => Vec::new(),
    }
}

fn handle_ws(conn: &mut TcpStream, mut buf: Vec<u8>, profile: Profile) {
    log("ws connected");
    let mut fragments: Option<Vec<u8>> = None;
    let outcome: Result<(), String> = (|| {
        loop {
            let head = read_exact(conn, &mut buf, 2).map_err(|e| format!("ended: {e}"))?;
            let fin = head[0] & 0x80 != 0;
            let opcode = head[0] & 0x0F;
            let masked = head[1] & 0x80 != 0;
            let mut length = u64::from(head[1] & 0x7F);
            // Fail closed on framing no real client produces:
            // unmasked client frames, RSV bits, unknown
            // opcodes, fragmented/oversized control frames and
            // non-minimal length encodings used to be answered
            // like well-formed RPC, so a broken client stack
            // captured a healthy-looking scene. A payload cap
            // keeps a garbage length from buffering unboundedly.
            if head[0] & 0x70 != 0 {
                return Err("protocol error: RSV bits set".into());
            }
            if !masked {
                return Err("protocol error: unmasked client frame".into());
            }
            if !matches!(opcode, 0x0 | 0x1 | 0x2 | 0x8 | 0x9 | 0xA) {
                return Err(format!("protocol error: unknown opcode 0x{opcode:x}"));
            }
            if length == 126 {
                let raw = read_exact(conn, &mut buf, 2).map_err(|e| format!("ended: {e}"))?;
                length = u64::from(u16::from_be_bytes([raw[0], raw[1]]));
                if length < 126 {
                    return Err("protocol error: non-minimal length encoding".into());
                }
            } else if length == 127 {
                let raw = read_exact(conn, &mut buf, 8).map_err(|e| format!("ended: {e}"))?;
                length = u64::from_be_bytes(raw.try_into().unwrap_or([0; 8]));
                if length <= 0xFFFF || length >> 63 != 0 {
                    return Err("protocol error: non-minimal length encoding".into());
                }
            }
            if opcode >= 0x8 && (!fin || length > 125) {
                return Err("protocol error: fragmented or oversized control frame".into());
            }
            if length > MAX_WS_PAYLOAD {
                return Err(format!("protocol error: frame payload {length} over cap"));
            }
            let mask = read_exact(conn, &mut buf, 4).map_err(|e| format!("ended: {e}"))?;
            let len = usize::try_from(length).map_err(|_| "protocol error: length".to_owned())?;
            let mut payload = read_exact(conn, &mut buf, len).map_err(|e| format!("ended: {e}"))?;
            for (i, byte) in payload.iter_mut().enumerate() {
                *byte ^= mask[i % 4];
            }
            let flow = match opcode {
                0x8 => {
                    if length == 1 {
                        return Err("protocol error: close frame with 1-byte payload".into());
                    }
                    report("ws close echo", ws_send(conn, 0x8, &payload));
                    WsFlow::Close
                }
                0x9 => {
                    ws_send(conn, 0xA, &payload).map_err(|e| format!("ended: {e}"))?;
                    WsFlow::Continue
                }
                0xA => WsFlow::Continue,
                _ => {
                    match (&mut fragments, opcode) {
                        (None, 0x0) => {
                            return Err("protocol error: continuation without a message".into());
                        }
                        (Some(_), 0x1 | 0x2) => {
                            return Err("protocol error: new message inside fragmented one".into());
                        }
                        (slot @ None, _) => *slot = Some(payload),
                        (Some(acc), _) => acc.extend_from_slice(&payload),
                    }
                    if fragments
                        .as_ref()
                        .is_some_and(|f| f.len() as u64 > MAX_WS_PAYLOAD)
                    {
                        return Err("protocol error: fragmented message over cap".into());
                    }
                    if fin {
                        let text = fragments.take().unwrap_or_default();
                        for frame in rpc_reply(&text, profile) {
                            ws_send(conn, 0x1, &frame).map_err(|e| format!("ended: {e}"))?;
                        }
                    }
                    WsFlow::Continue
                }
            };
            if matches!(flow, WsFlow::Close) {
                return Ok(());
            }
        }
    })();
    match outcome {
        Ok(()) => {}
        Err(e) if e.starts_with("protocol error") => {
            log(&format!("ws {e}"));
            report(
                "ws protocol close",
                ws_send(conn, 0x8, &1002u16.to_be_bytes()),
            );
        }
        Err(e) => log(&format!("ws {e}")),
    }
    log("ws closed");
}

fn http_error(conn: &mut TcpStream, status: &str, why: &str) {
    log(&format!("http rejected: {status} {why}"));
    let body = why.as_bytes();
    report(
        "http error head",
        write!(
            conn,
            "HTTP/1.1 {status}\r\ncontent-type: text/plain\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            body.len()
        ),
    );
    report("http error body", conn.write_all(body));
}

fn handle(mut conn: TcpStream, profile: Profile) {
    let mut buf: Vec<u8> = Vec::new();
    let head_end = loop {
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
        if buf.len() > 65536 {
            http_error(
                &mut conn,
                "431 Request Header Fields Too Large",
                "header block over cap",
            );
            return;
        }
        let mut chunk = [0u8; 65536];
        match conn.read(&mut chunk) {
            Ok(0) | Err(_) => return,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    };
    let rest = buf.split_off(head_end + 4);
    let text: String = buf[..head_end].iter().map(|b| *b as char).collect();
    let mut lines = text.lines();
    let request_line = lines.next().unwrap_or_default();
    log(&format!("http {request_line}"));
    let parts: Vec<&str> = request_line.split(' ').collect();
    if parts.len() != 3 || !parts[2].starts_with("HTTP/1.") {
        http_error(&mut conn, "400 Bad Request", "bad request line");
        return;
    }
    let (method, target) = (parts[0], parts[1]);
    let path = target.split('?').next().unwrap_or_default();
    let mut headers: HashMap<String, String> = HashMap::new();
    for line in lines {
        if !line.contains(':') || line.starts_with([' ', '\t']) {
            http_error(&mut conn, "400 Bad Request", "bad header line");
            return;
        }
        let (key, value) = line.split_once(':').unwrap_or_default();
        let key = key.trim().to_lowercase();
        if headers
            .insert(key.clone(), value.trim().to_owned())
            .is_some()
        {
            http_error(
                &mut conn,
                "400 Bad Request",
                &format!("duplicate header {key}"),
            );
            return;
        }
    }
    let tokens = |name: &str| -> HashSet<String> {
        headers
            .get(name)
            .map(|v| v.split(',').map(|t| t.trim().to_lowercase()).collect())
            .unwrap_or_default()
    };
    // Only the two boot exchanges are served. Anything else --
    // a wrong path, a GET wearing the session route, an
    // upgrade missing its key/version -- used to get the
    // session ticket with 200, so a client pointed at the
    // wrong endpoint captured as if it had booted.
    if tokens("upgrade").contains("websocket") {
        let key = headers
            .get("sec-websocket-key")
            .cloned()
            .unwrap_or_default();
        let key_ok = base64::engine::general_purpose::STANDARD
            .decode(&key)
            .is_ok_and(|decoded| decoded.len() == 16);
        if method != "GET"
            || !tokens("connection").contains("upgrade")
            || headers.get("sec-websocket-version").map(String::as_str) != Some("13")
            || !key_ok
        {
            http_error(&mut conn, "400 Bad Request", "malformed websocket upgrade");
            return;
        }
        let mut hasher = Sha1::new();
        hasher.update(key.as_bytes());
        hasher.update(WS_GUID.as_bytes());
        let accept = base64::engine::general_purpose::STANDARD.encode(hasher.finalize());
        report(
            "ws upgrade head",
            write!(
                conn,
                "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
            ),
        );
        handle_ws(&mut conn, rest, profile);
        return;
    }
    if method != "POST" || path != "/session" {
        http_error(
            &mut conn,
            "404 Not Found",
            "only POST /session and websocket upgrade",
        );
        return;
    }
    let body = br#"{"ticket":"parity"}"#;
    report(
        "session head",
        write!(
            conn,
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            body.len()
        ),
    );
    report("session body", conn.write_all(body));
    report("session shutdown", conn.shutdown(std::net::Shutdown::Both));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dup_keys_detected_by_value() {
        assert!(has_dup_keys(r#"{"a":1,"a":2}"#));
        assert!(has_dup_keys(r#"{"a":{"b":1,"b":2}}"#));
        assert!(has_dup_keys(r#"{"a":1,"\u0061":2}"#));
        assert!(!has_dup_keys(r#"{"a":{"a":1},"b":[{"a":2}]}"#));
        assert!(!has_dup_keys(r#"{"a":"} , \"a\" : 1"}"#));
    }

    #[test]
    fn rpc_reply_shapes() {
        let ok: Value = serde_json::from_slice(
            &rpc_reply(
                br#"{"jsonrpc":"2.0","id":7,"method":"threads.list","params":{}}"#,
                Profile::Sidebar,
            )[0],
        )
        .unwrap();
        assert_eq!(ok["id"], 7);
        assert_eq!(ok["result"]["threads"].as_array().unwrap().len(), 10);
        let parse: Value = serde_json::from_slice(&rpc_reply(b"{nope", Profile::Full)[0]).unwrap();
        assert_eq!(parse["error"]["code"], -32700);
        let invalid: Value =
            serde_json::from_slice(&rpc_reply(br#"{"id":1}"#, Profile::Full)[0]).unwrap();
        assert_eq!(invalid["error"]["code"], -32600);
        // Notification: no reply owed.
        assert!(rpc_reply(br#"{"method":"threads.list"}"#, Profile::Full).is_empty());
    }

    #[test]
    fn ws_accept_key_vector() {
        // RFC 6455 example.
        let mut hasher = Sha1::new();
        hasher.update(b"dGhlIHNhbXBsZSBub25jZQ==");
        hasher.update(WS_GUID.as_bytes());
        assert_eq!(
            base64::engine::general_purpose::STANDARD.encode(hasher.finalize()),
            "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
        );
    }
}
