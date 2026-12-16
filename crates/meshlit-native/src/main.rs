// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Sabbir Hassan Imon and respective contributors.

//! The Meshlit native host CLI.
//!
//! This is the replacement for the JVM as the host for the native engines.
//! Every engine that used to be reachable only through a JNI `.so` is
//! reachable from here: the HyperL graph contract and tensor engine, the
//! ggwave audio codec and the VT terminal parser.
//!
//! Nothing here invents a result. An engine that cannot run says so through
//! a non-zero exit and a plain reason.

mod console;

use std::io::Write;

use meshlit_native::{chat, companion, gibberlink, hyperl, terminal};

const USAGE: &str = "\
Meshlit native host — Rust, C and the engine ABI without a JVM.

Usage:
  meshlit-native console [--chat-port PORT]
  meshlit-native crawl PORT HTTPS_URL
  meshlit-native pair-test host|join LAN_IP:PORT|wan  (read invite on stdin)
  meshlit-native status
  meshlit-native hyperl version
  meshlit-native hyperl sum <value> [<value> ...]
  meshlit-native hyperl graph <op> <a> <b> ... [-- <values...>]
  meshlit-native hyperl precise-sum <value> [<value> ...]
  meshlit-native gibberlink encode <text>
  meshlit-native gibberlink roundtrip <text>
  meshlit-native terminal parse <text>
  meshlit-native terminal version

Operations for `hyperl graph`: add, multiply, relu, sum.
Each operation takes the indices of the two values it reads, counting the
inputs first and then each step's result in order.
";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = run(&args);
    std::process::exit(code);
}

fn run(args: &[String]) -> i32 {
    let command = match args.first() {
        None => {
            print!("{USAGE}");
            return 0;
        }
        Some(command) => command.as_str(),
    };
    let rest = &args[1..];

    match command {
        "pair-test" if rest.len() == 2 && matches!(rest[0].as_str(), "host" | "join") => {
            use std::io::Read;
            let mut token = String::new();
            if std::io::stdin()
                .take(34)
                .read_to_string(&mut token)
                .is_err()
            {
                return 2;
            }
            match meshlit_native::link::check(rest[0] == "host", &rest[1], token.trim()) {
                Ok(times) => {
                    println!("{}", serde_json::json!({"verified":5,"rtt_us":times}));
                    0
                }
                Err(e) => {
                    eprintln!("pair-test: {e}");
                    1
                }
            }
        }
        "--help" | "-h" | "help" => {
            print!("{USAGE}");
            0
        }
        "console" => match console::start(rest) {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("console: {error}");
                1
            }
        },
        "crawl" => match rest {
            [port, url] => match companion::crawl(port, url) {
                Ok(()) => 0,
                Err(error) => {
                    eprintln!("crawl: {error}");
                    1
                }
            },
            _ => {
                eprintln!("usage: meshlit-native crawl PORT HTTPS_URL");
                2
            }
        },
        "--chat-worker" if rest.len() == 1 => match chat::worker(&rest[0]) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("{e}");
                1
            }
        },
        "status" => status(),
        "hyperl" => hyperl_command(rest),
        "gibberlink" => gibberlink_command(rest),
        "terminal" => terminal_command(rest),
        other => {
            eprintln!("unknown command: {other}");
            eprint!("{USAGE}");
            2
        }
    }
}

fn status() -> i32 {
    println!("meshlit-native");
    println!("  hyperl version:   {}", hyperl::version());
    println!("  hyperl revision:  {}", meshlit_native::runtime_revision());
    println!("  gibberlink codec: available");
    println!("  terminal parser:  {}", terminal::version());
    println!("  hardware threads: {}", meshlit_native::hardware_threads());
    0
}

fn hyperl_command(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("version") => {
            println!("{}", hyperl::version());
            0
        }
        Some("sum") => {
            let values = match parse_floats(&args[1..]) {
                Ok(values) => values,
                Err(message) => {
                    eprintln!("{message}");
                    return 2;
                }
            };
            if values.is_empty() {
                eprintln!("sum needs at least one value");
                return 2;
            }
            let graph = hyperl::execute(
                &[values],
                &[hyperl::Step {
                    operation: hyperl::Operation::Sum,
                    a: 0,
                    b: 0,
                }],
                None,
            );
            match graph {
                Ok(graph) => {
                    println!("{}", graph.outputs[0][0]);
                    0
                }
                Err(status) => {
                    eprintln!("hyperl sum failed: {status}");
                    1
                }
            }
        }
        Some("precise-sum") => {
            let values = match parse_floats(&args[1..]) {
                Ok(values) => values,
                Err(message) => {
                    eprintln!("{message}");
                    return 2;
                }
            };
            if values.is_empty() {
                eprintln!("precise-sum needs at least one value");
                return 2;
            }
            match hyperl::sum_precise(&values, None) {
                Ok(sum) => {
                    println!("{sum}");
                    0
                }
                Err(status) => {
                    eprintln!("hyperl precise-sum failed: {status}");
                    1
                }
            }
        }
        Some("graph") => hyperl_graph(&args[1..]),
        _ => {
            eprintln!("usage: meshlit-native hyperl <version|sum|precise-sum|graph>");
            2
        }
    }
}

/// Run a graph: `graph <op> <a> <b> ... -- <values...>`.
///
/// The first input vector holds every value; each operation reads two
/// values by index and produces the next.
fn hyperl_graph(args: &[String]) -> i32 {
    let separator = match args.iter().position(|arg| arg == "--") {
        Some(index) => index,
        None => {
            eprintln!("graph needs a -- separator before its values");
            return 2;
        }
    };
    let operation_args = &args[..separator];
    let values = match parse_floats(&args[separator + 1..]) {
        Ok(values) => values,
        Err(message) => {
            eprintln!("{message}");
            return 2;
        }
    };
    if values.is_empty() {
        eprintln!("graph needs at least one value");
        return 2;
    }
    if operation_args.len() < 3 || operation_args.len() % 3 != 0 {
        eprintln!("graph needs an operation followed by two indices, repeated");
        return 2;
    }

    let mut steps = Vec::new();
    for chunk in operation_args.chunks(3) {
        let operation = match chunk[0].as_str() {
            "add" => hyperl::Operation::Add,
            "multiply" => hyperl::Operation::Multiply,
            "relu" => hyperl::Operation::Relu,
            "sum" => hyperl::Operation::Sum,
            other => {
                eprintln!("unknown operation: {other}");
                return 2;
            }
        };
        let a: usize = match chunk[1].parse() {
            Ok(value) => value,
            Err(_) => {
                eprintln!("not an index: {}", chunk[1]);
                return 2;
            }
        };
        let b: usize = match chunk[2].parse() {
            Ok(value) => value,
            Err(_) => {
                eprintln!("not an index: {}", chunk[2]);
                return 2;
            }
        };
        steps.push(hyperl::Step { operation, a, b });
    }

    match hyperl::execute(&[values], &steps, None) {
        Ok(graph) => {
            for (i, output) in graph.outputs.iter().enumerate() {
                let joined: Vec<String> = output.iter().map(|v| v.to_string()).collect();
                println!("step {}: {}", i + 1, joined.join(" "));
            }
            0
        }
        Err(status) => {
            eprintln!("hyperl graph failed: {status}");
            1
        }
    }
}

fn gibberlink_command(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("encode") => {
            let text = match args.get(1) {
                Some(text) => text.as_str(),
                None => {
                    eprintln!("encode needs a text argument");
                    return 2;
                }
            };
            let codec = match gibberlink::Codec::open() {
                Ok(codec) => codec,
                Err(status) => {
                    eprintln!("could not open the audio codec: {status}");
                    return 1;
                }
            };
            match codec.encode(text.as_bytes()) {
                Ok(pcm) => {
                    println!("{} samples", pcm.len());
                    0
                }
                Err(status) => {
                    eprintln!("encode failed: {status}");
                    1
                }
            }
        }
        Some("roundtrip") => {
            let text = match args.get(1) {
                Some(text) => text.as_str(),
                None => {
                    eprintln!("roundtrip needs a text argument");
                    return 2;
                }
            };
            let codec = match gibberlink::Codec::open() {
                Ok(codec) => codec,
                Err(status) => {
                    eprintln!("could not open the audio codec: {status}");
                    return 1;
                }
            };
            let pcm = match codec.encode(text.as_bytes()) {
                Ok(pcm) => pcm,
                Err(status) => {
                    eprintln!("encode failed: {status}");
                    return 1;
                }
            };
            match codec.decode_stream(&pcm) {
                Ok(Some(decoded)) => {
                    let decoded = String::from_utf8_lossy(&decoded);
                    println!("{decoded}");
                    if decoded == text {
                        0
                    } else {
                        eprintln!("the decoded text does not match the input");
                        1
                    }
                }
                Ok(None) => {
                    eprintln!("decode failed: the waveform carries no payload");
                    1
                }
                Err(status) => {
                    eprintln!("decode failed: {status}");
                    1
                }
            }
        }
        _ => {
            eprintln!("usage: meshlit-native gibberlink <encode|roundtrip> <text>");
            2
        }
    }
}

fn terminal_command(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("version") => {
            println!("{}", terminal::version());
            0
        }
        Some("parse") => {
            let text = match args.get(1) {
                Some(text) => text.as_str(),
                None => {
                    eprintln!("parse needs a text argument");
                    return 2;
                }
            };
            let parsed = terminal::parse(text.as_bytes());
            let stdout = std::io::stdout();
            let mut out = stdout.lock();
            for action in &parsed.actions {
                let _ = writeln!(
                    out,
                    "{:?} aux0={} aux1={} aux2={} params={:?}",
                    action.kind, action.aux0, action.aux1, action.aux2, action.params
                );
            }
            0
        }
        _ => {
            eprintln!("usage: meshlit-native terminal <version|parse>");
            2
        }
    }
}

fn parse_floats(args: &[String]) -> Result<Vec<f32>, String> {
    args.iter()
        .map(|arg| {
            arg.parse::<f32>()
                .map_err(|_| format!("not a number: {arg}"))
        })
        .collect()
}
