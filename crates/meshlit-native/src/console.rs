// SPDX-License-Identifier: Apache-2.0
use std::io::{self, BufRead, IsTerminal, Read, Write};

const HELP: &str = "/status             Available engines and hardware threads
/ask TEXT           Ask the configured local model
/clear              Clear this conversation
/version            HyperL version
/sum NUMBERS        Sum a vector
/precise-sum NUMBERS  Compensated sum
/audio TEXT         Encode and decode a message locally
/terminal TEXT      Inspect terminal parser actions
/help               Show commands
/quit               Close the console";

pub fn start(args: &[String]) -> io::Result<()> {
    let mut chat = match args {
        [] => None,
        [flag, port] if flag == "--chat-port" => {
            Some(super::chat::Chat::new(port).map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidInput, "choose a port from 1 to 65535")
            })?)
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "usage: console [--chat-port PORT]",
            ))
        }
    };
    let stdin = io::stdin();
    let interactive = stdin.is_terminal() && io::stdout().is_terminal();
    let mut input = stdin.lock();
    let mut line = String::new();
    if interactive {
        println!("MeshLit native console\n{HELP}");
    }
    loop {
        if interactive {
            print!("meshlit> ");
            io::stdout().flush()?;
        }
        line.clear();
        const MAX_LINE_BYTES: u64 = 65_536;
        if (&mut input).take(MAX_LINE_BYTES + 1).read_line(&mut line)? == 0 {
            return Ok(());
        }
        if line.len() as u64 > MAX_LINE_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "command exceeds 64 KiB",
            ));
        }
        let line = line.trim_end_matches(['\r', '\n']).trim_start();
        if line.is_empty() {
            continue;
        }
        let (name, args) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let args = args.trim_start();
        match name {
            "/quit" if args.is_empty() => return Ok(()),
            "/help" if args.is_empty() => println!("{HELP}"),
            "/status" if args.is_empty() => {
                super::status();
            }
            "/version" if args.is_empty() => {
                super::hyperl_command(&["version".into()]);
            }
            "/ask" => match &mut chat {
                Some(chat) => match chat.ask(args) {
                    Ok(reply) => println!("{reply}"),
                    Err(error) => eprintln!("Local chat: {error}"),
                },
                None => eprintln!("Start the console with --chat-port PORT for a local model."),
            },
            "/clear" if args.is_empty() => {
                if let Some(chat) = &mut chat {
                    chat.clear();
                    println!("Conversation cleared.");
                }
            }
            "/sum" | "/precise-sum" => {
                let values = std::iter::once(&name[1..])
                    .chain(args.split_whitespace())
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                super::hyperl_command(&values);
            }
            "/audio" if !args.is_empty() => {
                super::gibberlink_command(&["roundtrip".into(), args.into()]);
            }
            "/terminal" if !args.is_empty() => {
                super::terminal_command(&["parse".into(), args.into()]);
            }
            _ => eprintln!("Unknown or incomplete command. Use /help for available commands."),
        }
    }
}
