//! A small HTTP server for the download tests. It serves one file, honours `Range` and
//! `If-Range`, and can misbehave on purpose: cut the connection halfway, ignore the
//! range, answer another range than the one asked for.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug)]
pub enum Act {
    /// Serve what was asked.
    Normal,
    /// Send the headers and this many bytes of the body, then drop the connection.
    Cut(usize),
    /// Answer 200 with the whole file, ignoring `Range`.
    IgnoreRange,
    /// Answer 206 starting this many bytes before the offset asked for.
    StartEarlier(u64),
    /// Answer nothing for a few seconds, then close (the next requests are served meanwhile).
    Hang,
}

#[derive(Clone)]
pub struct Server {
    pub url: String,
    /// Offset asked for by each request (`None` = no `Range`).
    pub asked: Arc<Mutex<Vec<Option<u64>>>>,
    /// The file served; a test may change it to play a new version on the server.
    pub data: Arc<Mutex<Vec<u8>>>,
    pub etag: Arc<Mutex<String>>,
}

pub fn serve(data: Vec<u8>, plan: Vec<Act>) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/file.vcf.gz", listener.local_addr().unwrap());
    let s = Server {
        url,
        asked: Arc::default(),
        data: Arc::new(Mutex::new(data)),
        etag: Arc::new(Mutex::new("\"v1\"".into())),
    };
    let s2 = s.clone();
    std::thread::spawn(move || {
        for (n, conn) in listener.incoming().enumerate() {
            let Ok(conn) = conn else { continue };
            let act = plan.get(n).copied().unwrap_or(Act::Normal);
            if matches!(act, Act::Hang) {
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(4));
                    drop(conn);
                });
                continue;
            }
            let _ = answer(&s2, conn, act);
        }
    });
    s
}

fn answer(s: &Server, mut conn: TcpStream, act: Act) -> std::io::Result<()> {
    let mut r = BufReader::new(conn.try_clone()?);
    let mut range = None;
    let mut if_range = None;
    loop {
        let mut line = String::new();
        if r.read_line(&mut line)? == 0 || line == "\r\n" {
            break;
        }
        let l = line.to_ascii_lowercase();
        if let Some(v) = l.strip_prefix("range: bytes=") {
            range = v.trim().trim_end_matches('-').parse::<u64>().ok();
        }
        if let Some(v) = line.strip_prefix("If-Range: ").or_else(|| line.strip_prefix("if-range: ")) {
            if_range = Some(v.trim().to_string());
        }
    }
    s.asked.lock().unwrap().push(range);
    let data = s.data.lock().unwrap().clone();
    let etag = s.etag.lock().unwrap().clone();
    let len = data.len() as u64;
    // `If-Range` that no longer matches: the whole file, as RFC 9110 says.
    let range = if if_range.is_some_and(|v| v != etag) { None } else { range };
    let range = if matches!(act, Act::IgnoreRange) { None } else { range };
    let head = |status: &str, extra: String, body_len: u64| {
        format!(
            "HTTP/1.1 {status}\r\nContent-Length: {body_len}\r\nETag: {etag}\r\nAccept-Ranges: bytes\r\nConnection: close\r\n{extra}\r\n"
        )
    };
    let (head, body) = match range {
        Some(start) if start >= len => (head("416 Range Not Satisfiable", format!("Content-Range: bytes */{len}\r\n"), 0), &[][..]),
        Some(start) => {
            let start = match act {
                Act::StartEarlier(k) => start.saturating_sub(k),
                _ => start,
            };
            let body = &data[start as usize..];
            (head("206 Partial Content", format!("Content-Range: bytes {start}-{}/{len}\r\n", len - 1), body.len() as u64), body)
        }
        None => (head("200 OK", String::new(), len), &data[..]),
    };
    conn.write_all(head.as_bytes())?;
    let body = match act {
        Act::Cut(n) => &body[..n.min(body.len())],
        _ => body,
    };
    for c in body.chunks(16 * 1024) {
        conn.write_all(c)?;
    }
    conn.flush()?;
    // Dropping the connection with the body unfinished is the cut.
    let _ = conn.shutdown(std::net::Shutdown::Both);
    Ok(())
}

/// Bytes that do not repeat, so a misplaced piece always shows.
pub fn noise(n: usize, seed: u64) -> Vec<u8> {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    (0..n)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}
