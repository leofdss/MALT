use std::{
    ffi::OsString,
    io,
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
};

const HELP: &str = "MALT Aids Language Training\n\nUsage:\n  malt serve [--bind ADDRESS] [--vault DIRECTORY]\n  malt --help\n  malt --version\n\nThe default bind is 127.0.0.1:8732. Only loopback addresses are accepted.";

#[derive(Debug, PartialEq)]
enum Command {
    Help,
    Version,
    Serve {
        bind: SocketAddr,
        vault: Option<PathBuf>,
    },
}

fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Command, &'static str> {
    match args.next().as_deref().and_then(|arg| arg.to_str()) {
        Some("--help" | "-h") if args.next().is_none() => return Ok(Command::Help),
        Some("--version" | "-V") if args.next().is_none() => return Ok(Command::Version),
        Some("serve") => {}
        _ => return Err("expected serve, --help, or --version (see --help)"),
    }

    let mut bind = None;
    let mut vault = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--bind") if bind.is_none() => {
                let address: SocketAddr = args
                    .next()
                    .and_then(|value| value.to_str()?.parse().ok())
                    .ok_or("--bind requires an IP address and port")?;
                if !address.ip().is_loopback() {
                    return Err("--bind requires a loopback address");
                }
                bind = Some(address);
            }
            Some("--vault") if vault.is_none() => {
                vault = Some(PathBuf::from(
                    args.next()
                        .filter(|value| {
                            !value.is_empty() && !value.to_string_lossy().starts_with("--")
                        })
                        .ok_or("--vault requires a directory")?,
                ));
            }
            _ => return Err("unknown or duplicate serve option (see --help)"),
        }
    }

    Ok(Command::Serve {
        bind: bind.unwrap_or_else(|| SocketAddr::from((Ipv4Addr::LOCALHOST, 8732))),
        vault,
    })
}

pub(crate) fn run() -> io::Result<()> {
    match parse(std::env::args_os().skip(1)).map_err(io::Error::other)? {
        Command::Help => println!("{HELP}"),
        Command::Version => println!("malt {}", env!("CARGO_PKG_VERSION")),
        Command::Serve { bind, vault } => {
            tokio::runtime::Builder::new_current_thread()
                .enable_io()
                .build()?
                .block_on(crate::server::serve(bind, vault))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_defaults_and_ipv6_loopback() {
        assert_eq!(
            parse(["serve"].map(OsString::from).into_iter()),
            Ok(Command::Serve {
                bind: "127.0.0.1:8732".parse().unwrap(),
                vault: None,
            })
        );
        assert_eq!(
            parse(
                ["serve", "--bind", "[::1]:9000", "--vault", "a b"]
                    .map(OsString::from)
                    .into_iter()
            ),
            Ok(Command::Serve {
                bind: "[::1]:9000".parse().unwrap(),
                vault: Some(PathBuf::from("a b")),
            })
        );
    }

    #[test]
    fn rejects_non_loopback_and_missing_option_values() {
        for args in [
            vec!["serve", "--bind", "0.0.0.0:9000"],
            vec!["serve", "--bind"],
            vec!["serve", "--vault", "--bind"],
            vec!["serve", "--vault", "one", "--vault", "two"],
        ] {
            assert!(parse(args.into_iter().map(OsString::from)).is_err());
        }
    }
}
