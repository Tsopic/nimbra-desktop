//! `nimbra-perf`: synthetic native benchmarks of the mail engine's hot paths, and the
//! training run for profile-guided optimization (`scripts/pgo-macos.sh`). Everything it
//! reads is made up here (example.com and example.org addresses, invented text): no account,
//! no keychain, no network, no file but the report it is asked to write.
//!
//!   nimbra-perf [--train] [--label <name>] [--out <file.json>]
//!
//! `--train` runs each workload long enough to profile it and skips the statistics; without
//! it each workload is timed (median, fastest and slowest of several samples, nanoseconds
//! per iteration). The report holds names and numbers only.
//!
//! The workloads stand for what the app does on every launch and folder switch: parsing
//! messages (MIME, headers, previews), turning their HTML into what the reader draws,
//! cleaning signatures, and reconciling a cached list with a fresh one (`listing::merge`,
//! the newest-first sort and what is kept of a list). It is not shipped in the app bundle.

use std::hint::black_box;
use std::time::{Duration, Instant};

use nimbra_core::listing::{self, Row};
use nimbra_core::mail::Receiver;
use nimbra_core::{mailto, mime, rich, signature};

/// Messages of each kind in the synthetic corpus.
const CORPUS: usize = 24;
/// Rows in the synthetic cached list.
const LIST_ROWS: usize = 2_000;
/// Timed samples per workload.
const SAMPLES: usize = 9;
/// How long one timed sample runs, about.
const SAMPLE_TIME: Duration = Duration::from_millis(40);
/// How long `--train` runs each workload.
const TRAIN_TIME: Duration = Duration::from_millis(400);

/// A 1×1 transparent PNG, the inline picture of the `related` messages.
const PIXEL_PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

struct Workload {
    name: &'static str,
    run: Box<dyn Fn() -> usize>,
}

struct Timing {
    name: &'static str,
    iterations: u64,
    median_ns: u64,
    min_ns: u64,
    max_ns: u64,
}

fn main() -> std::process::ExitCode {
    let mut train = false;
    let mut label = String::from("run");
    let mut out: Option<std::path::PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--train" => train = true,
            "--label" => label = sanitize(&args.next().unwrap_or_default()),
            "--out" => out = args.next().map(Into::into),
            "-h" | "--help" => {
                println!("usage: nimbra-perf [--train] [--label <name>] [--out <file.json>]");
                return std::process::ExitCode::SUCCESS;
            }
            other => {
                eprintln!("nimbra-perf: unknown argument {other:?}");
                return std::process::ExitCode::from(2);
            }
        }
    }

    let started = Instant::now();
    let workloads = workloads();
    let mut timings = Vec::new();
    for workload in &workloads {
        if train {
            let deadline = Instant::now() + TRAIN_TIME;
            let mut iterations = 0u64;
            while Instant::now() < deadline {
                black_box((workload.run)());
                iterations += 1;
            }
            println!(
                "nimbra-perf: trained {:<22} {iterations} iterations",
                workload.name
            );
        } else {
            let timing = time(workload);
            println!(
                "nimbra-perf: {:<22} median {:>10} ns  min {:>10} ns  max {:>10} ns",
                timing.name, timing.median_ns, timing.min_ns, timing.max_ns
            );
            timings.push(timing);
        }
    }

    let report = serde_json::json!({
        "schema": 1,
        "tool": "nimbra-perf",
        "label": label,
        "mode": if train { "train" } else { "bench" },
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "total_ms": u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        "workloads": timings.iter().map(|t| serde_json::json!({
            "name": t.name,
            "iterations_per_sample": t.iterations,
            "median_ns": t.median_ns,
            "min_ns": t.min_ns,
            "max_ns": t.max_ns,
        })).collect::<Vec<_>>(),
    });
    if let Some(out) = out {
        let text = serde_json::to_string_pretty(&report).unwrap_or_default();
        if let Err(error) = std::fs::write(&out, text + "\n") {
            eprintln!("nimbra-perf: could not write {}: {error}", out.display());
            return std::process::ExitCode::FAILURE;
        }
    }
    std::process::ExitCode::SUCCESS
}

/// Letters, digits, `.`, `_` and `-` only, at most 40: a label goes into the report as is.
fn sanitize(label: &str) -> String {
    label
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        .take(40)
        .collect()
}

/// Times `workload`: enough iterations per sample to last about `SAMPLE_TIME`, then
/// `SAMPLES` samples.
fn time(workload: &Workload) -> Timing {
    // Warm up and find the iterations per sample.
    let mut iterations = 1u64;
    loop {
        let started = Instant::now();
        for _ in 0..iterations {
            black_box((workload.run)());
        }
        let elapsed = started.elapsed();
        if elapsed >= SAMPLE_TIME / 4 || iterations >= 1 << 24 {
            let per = elapsed.as_nanos().max(1) / u128::from(iterations);
            iterations = u64::try_from(SAMPLE_TIME.as_nanos() / per.max(1))
                .unwrap_or(u64::MAX)
                .clamp(1, 1 << 24);
            break;
        }
        iterations *= 2;
    }
    let mut per_iteration: Vec<u64> = (0..SAMPLES)
        .map(|_| {
            let started = Instant::now();
            for _ in 0..iterations {
                black_box((workload.run)());
            }
            let nanos = started.elapsed().as_nanos() / u128::from(iterations);
            u64::try_from(nanos).unwrap_or(u64::MAX)
        })
        .collect();
    per_iteration.sort_unstable();
    Timing {
        name: workload.name,
        iterations,
        median_ns: per_iteration[SAMPLES / 2],
        min_ns: per_iteration[0],
        max_ns: per_iteration[SAMPLES - 1],
    }
}

fn workloads() -> Vec<Workload> {
    let plain: Vec<Vec<u8>> = (0..CORPUS).map(plain_message).collect();
    let alternative: Vec<Vec<u8>> = (0..CORPUS).map(alternative_message).collect();
    let related: Vec<Vec<u8>> = (0..CORPUS).map(related_message).collect();
    let headers: Vec<Vec<u8>> = alternative.iter().map(|raw| header_block(raw)).collect();
    let html: Vec<String> = (0..CORPUS).map(newsletter_html).collect();
    let signatures: Vec<String> = (0..CORPUS).map(signature_html).collect();
    let links: Vec<String> = (0..CORPUS).map(mailto_link).collect();
    let (cached, fresh) = lists();

    let all_messages: Vec<Vec<u8>> = plain
        .iter()
        .chain(&alternative)
        .chain(&related)
        .cloned()
        .collect();
    let snippets = all_messages.clone();
    vec![
        Workload {
            name: "mime_message_plain",
            run: Box::new(move || {
                plain
                    .iter()
                    .filter_map(|raw| mime::message(raw, "k", &Receiver::Nobody))
                    .count()
            }),
        },
        Workload {
            name: "mime_message_html",
            run: Box::new(move || {
                alternative
                    .iter()
                    .filter_map(|raw| mime::message(raw, "k", &Receiver::Nobody))
                    .count()
            }),
        },
        Workload {
            name: "mime_message_inline",
            run: Box::new(move || {
                related
                    .iter()
                    .filter_map(|raw| mime::message(raw, "k", &Receiver::Nobody))
                    .count()
            }),
        },
        Workload {
            name: "mime_headers",
            run: Box::new(move || headers.iter().filter_map(|raw| mime::headers(raw)).count()),
        },
        Workload {
            name: "mime_snippet",
            run: Box::new(move || snippets.iter().map(|raw| mime::snippet(raw).len()).sum()),
        },
        Workload {
            name: "rich_from_html",
            run: Box::new(move || html.iter().map(|html| rich::from_html(html).len()).sum()),
        },
        Workload {
            name: "signature_clean",
            run: Box::new(move || {
                signatures
                    .iter()
                    .map(|html| {
                        signature::clean_message(html).len() + signature::to_text(html).len()
                    })
                    .sum()
            }),
        },
        Workload {
            name: "mailto_parse",
            run: Box::new(move || links.iter().filter_map(|link| mailto::parse(link)).count()),
        },
        Workload {
            name: "list_cached_merge",
            run: Box::new(move || {
                let mut merged = listing::merge(&cached, fresh.clone());
                listing::sort_newest_first(&mut merged);
                listing::kept(merged.iter()).len()
            }),
        },
    ]
}

// ------------------------------------------------------------------ synthetic corpus

const NAMES: [&str; 8] = [
    "Ada Example",
    "Ben Sample",
    "Chloé Démo",
    "Dmitri Тест",
    "Emi 例",
    "Farah Placeholder",
    "Gus Fixture",
    "Hana Mock",
];

const WORDS: [&str; 16] = [
    "quarterly",
    "roadmap",
    "invoice",
    "draft",
    "review",
    "garden",
    "lunch",
    "tickets",
    "budget",
    "harbour",
    "schedule",
    "photos",
    "release",
    "notes",
    "weekend",
    "update",
];

fn person(i: usize) -> (&'static str, String) {
    let name = NAMES[i % NAMES.len()];
    (name, format!("user{}@example.com", i % 97))
}

fn sentence(i: usize, words: usize) -> String {
    (0..words)
        .map(|w| WORDS[(i * 7 + w * 3) % WORDS.len()])
        .collect::<Vec<_>>()
        .join(" ")
}

fn date(i: usize) -> String {
    format!(
        "Mon, {:02} Dec 2026 {:02}:{:02}:00 +0000",
        1 + i % 28,
        i % 24,
        (i * 7) % 60
    )
}

fn common_headers(i: usize, content_type: &str) -> String {
    let (from_name, from) = person(i);
    let (to_name, to) = person(i + 3);
    format!(
        "From: \"{from_name}\" <{from}>\r\n\
         To: \"{to_name}\" <{to}>, user{}@example.org\r\n\
         Cc: list{}@example.org\r\n\
         Subject: =?UTF-8?B?{}?=\r\n\
         Date: {}\r\n\
         Message-ID: <synthetic-{i}@example.com>\r\n\
         In-Reply-To: <synthetic-{}@example.com>\r\n\
         References: <synthetic-{}@example.com> <synthetic-{}@example.com>\r\n\
         Authentication-Results: mx.example.net; dkim=pass header.d=example.com; spf=pass\r\n\
         MIME-Version: 1.0\r\n\
         Content-Type: {content_type}\r\n",
        i + 11,
        i % 5,
        base64(format!("Re: {} ✓ {}", sentence(i, 4), i).as_bytes()),
        date(i),
        i.saturating_sub(1),
        i.saturating_sub(2),
        i.saturating_sub(1),
    )
}

/// Plain text with a quoted reply chain, quoted-printable UTF-8.
fn plain_message(i: usize) -> Vec<u8> {
    let mut body = String::new();
    for p in 0..6 {
        body.push_str(&format!("{}.\r\n\r\n", sentence(i + p, 18)));
    }
    for depth in 1..=3 {
        let quote = ">".repeat(depth);
        body.push_str(&format!(
            "On {}, {} wrote:\r\n",
            date(i + depth),
            person(i + depth).0
        ));
        for line in 0..8 {
            body.push_str(&format!("{quote} {}\r\n", sentence(i + line * depth, 12)));
        }
    }
    body.push_str("-- \r\nAda Example\r\nCaf=C3=A9 Street 1\r\n");
    let mut raw = common_headers(i, "text/plain; charset=utf-8");
    raw.push_str("Content-Transfer-Encoding: quoted-printable\r\n\r\n");
    raw.push_str(&body);
    raw.into_bytes()
}

/// multipart/alternative: text and a newsletter-like HTML part.
fn alternative_message(i: usize) -> Vec<u8> {
    let boundary = format!("alt-{i}");
    let mut raw = common_headers(
        i,
        &format!("multipart/alternative; boundary=\"{boundary}\""),
    );
    raw.push_str(&format!(
        "\r\n--{boundary}\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{}\r\n\
         --{boundary}\r\nContent-Type: text/html; charset=utf-8\r\n\
         Content-Transfer-Encoding: base64\r\n\r\n{}\r\n--{boundary}--\r\n",
        sentence(i, 60),
        wrap(&base64(newsletter_html(i).as_bytes())),
    ));
    raw.into_bytes()
}

/// multipart/related: HTML with a picture embedded by cid, which is inlined as a data URL.
fn related_message(i: usize) -> Vec<u8> {
    let boundary = format!("rel-{i}");
    let html = format!(
        "<html><body><p>{}</p><img src=\"cid:logo{i}@example.com\" alt=\"logo\">\
         <blockquote><p>{}</p></blockquote></body></html>",
        sentence(i, 30),
        sentence(i + 1, 40)
    );
    let mut raw = common_headers(i, &format!("multipart/related; boundary=\"{boundary}\""));
    raw.push_str(&format!(
        "\r\n--{boundary}\r\nContent-Type: text/html; charset=utf-8\r\n\r\n{html}\r\n\
         --{boundary}\r\nContent-Type: image/png\r\nContent-ID: <logo{i}@example.com>\r\n\
         Content-Transfer-Encoding: base64\r\n\r\n{PIXEL_PNG}\r\n--{boundary}--\r\n"
    ));
    raw.into_bytes()
}

fn header_block(raw: &[u8]) -> Vec<u8> {
    let end = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map_or(raw.len(), |at| at + 4);
    raw[..end].to_vec()
}

/// A newsletter: tables, links, remote pictures (never fetched: `from_html` only lays out).
fn newsletter_html(i: usize) -> String {
    let mut html = String::from(
        "<!doctype html><html><head><style>td{padding:4px} .x{color:#333}</style></head><body>",
    );
    html.push_str(&format!("<h1>{}</h1>", sentence(i, 5)));
    html.push_str("<table role=\"presentation\" width=\"100%\">");
    for row in 0..12 {
        html.push_str(&format!(
            "<tr><td><img src=\"https://images.example.com/{i}/{row}.png\" width=\"64\" \
             height=\"64\" alt=\"\"></td><td class=\"x\"><b>{}</b><br>{} \
             <a href=\"https://example.com/item/{row}?ref=synthetic\">Read more</a></td></tr>",
            sentence(i + row, 4),
            sentence(i + row * 2, 24)
        ));
    }
    html.push_str("</table><ul>");
    for item in 0..6 {
        html.push_str(&format!("<li><i>{}</i></li>", sentence(i + item, 8)));
    }
    html.push_str(&format!(
        "</ul><blockquote>{}</blockquote><p style=\"font-size:11px\">\
         <a href=\"https://example.com/unsubscribe\">Unsubscribe</a></p></body></html>",
        sentence(i, 50)
    ));
    html
}

fn signature_html(i: usize) -> String {
    let (name, address) = person(i);
    format!(
        "<div style=\"font-family:Arial\"><b>{name}</b><br><span style=\"color:#888\">{}</span>\
         <br><a href=\"mailto:{address}\">{address}</a> · <a href=\"https://example.com\">\
         example.com</a><br><img src=\"https://images.example.com/sig{i}.png\" width=\"120\">\
         <script>alert(1)</script><table><tr><td>{}</td></tr></table></div>",
        sentence(i, 3),
        sentence(i + 1, 10)
    )
}

fn mailto_link(i: usize) -> String {
    format!(
        "mailto:user{i}@example.com,user{}@example.org?cc=cc{i}@example.com&subject={}&body={}",
        i + 1,
        sentence(i, 3).replace(' ', "%20"),
        sentence(i, 20).replace(' ', "%20")
    )
}

/// A cached list (each row's conversation loaded) and the fresh listing that replaces it:
/// most rows unchanged, every seventh with a new reply, some new and some gone.
fn lists() -> (Vec<Row>, Vec<Row>) {
    let row = |i: usize, reply: bool| Row {
        id: Some(format!("thread-{i:05}")),
        sender: person(i).0.to_string(),
        sender_address: person(i).1,
        subject: sentence(i, 5),
        snippet: if reply {
            sentence(i + 1, 14)
        } else {
            sentence(i, 14)
        },
        timestamp_ms: 1_796_000_000_000 - (i as i64) * 61_000 + i64::from(reply) * 3_600_000,
        thread: (i.is_multiple_of(3)).then(|| (2 + i % 5).to_string()),
        unread: i.is_multiple_of(4),
        starred: i.is_multiple_of(17),
        labels: vec!["INBOX".into(), format!("Label_{}", i % 6)],
        ..Row::default()
    };
    let cached = (0..LIST_ROWS)
        .map(|i| Row {
            loaded: true,
            ..row(i, false)
        })
        .collect();
    let fresh = (40..LIST_ROWS + 40)
        .map(|i| row(i, i.is_multiple_of(7)))
        .collect();
    (cached, fresh)
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// Base64 in 76-column lines, as mail carries it.
fn wrap(text: &str) -> String {
    text.as_bytes()
        .chunks(76)
        .map(|line| std::str::from_utf8(line).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\r\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_synthetic_corpus_parses() {
        for i in 0..3 {
            assert!(mime::message(&plain_message(i), "k", &Receiver::Nobody).is_some());
            assert!(mime::message(&alternative_message(i), "k", &Receiver::Nobody).is_some());
            assert!(mime::message(&related_message(i), "k", &Receiver::Nobody).is_some());
            assert!(mime::headers(&header_block(&alternative_message(i))).is_some());
            assert!(mailto::parse(&mailto_link(i)).is_some());
            assert!(!rich::from_html(&newsletter_html(i)).is_empty());
        }
    }

    #[test]
    fn every_workload_does_work() {
        for workload in workloads() {
            assert!((workload.run)() > 0, "{} did nothing", workload.name);
        }
    }

    #[test]
    fn labels_are_sanitized() {
        assert_eq!(sanitize("pgo use/../x y"), "pgouse..xy");
        assert_eq!(sanitize(&"a".repeat(80)).len(), 40);
    }
}
