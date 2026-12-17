#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Get { key: String },
    Set { key: String, value: String, ttl_secs: Option<u64> },
    Delete { keys: Vec<String> },
    Ping(Option<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ParseError {
    EmptyInput,
    UnknownCommand(String),
    InvalidArity { command: &'static str, expected: &'static str },
    InvalidTtl(String),
}

/// Parses CLI/protocol lines using `let...else`, slice patterns (`[head, tail @ ..]`),
/// match guards, and `@` bindings.
pub fn parse_command(line: &str) -> Result<Command, ParseError> {
    let tokens: Vec<&str> = line.split_whitespace().collect();

    // Refutable slice pattern handled via `let...else` (diverging early return):
    let [verb, args @ ..] = tokens.as_slice() else {
        return Err(ParseError::EmptyInput);
    };

    match (verb.to_ascii_uppercase().as_str(), args) {
        ("PING", []) => Ok(Command::Ping(None)),
        ("PING", [msg]) => Ok(Command::Ping(Some((*msg).to_string()))),
        ("PING", _) => Err(ParseError::InvalidArity {
            command: "PING",
            expected: "0 or 1 arguments",
        }),
        ("GET", [key]) if !key.is_empty() => Ok(Command::Get {
            key: (*key).to_string(),
        }),
        ("GET", _) => Err(ParseError::InvalidArity {
            command: "GET",
            expected: "<key>",
        }),
        ("SET", [key, value]) => Ok(Command::Set {
            key: (*key).to_string(),
            value: (*value).to_string(),
            ttl_secs: None,
        }),
        ("SET", [key, value, ttl_raw]) => {
            let Ok(ttl @ 1..=86_400) = ttl_raw.parse::<u64>() else {
                return Err(ParseError::InvalidTtl((*ttl_raw).to_string()));
            };
            Ok(Command::Set {
                key: (*key).to_string(),
                value: (*value).to_string(),
                ttl_secs: Some(ttl),
            })
        }
        ("SET", _) => Err(ParseError::InvalidArity {
            command: "SET",
            expected: "<key> <value> [ttl_1_to_86400]",
        }),
        ("DEL", [first, rest @ ..]) => {
            let mut keys = Vec::with_capacity(1 + rest.len());
            keys.push((*first).to_string());
            keys.extend(rest.iter().map(|k| (*k).to_string()));
            Ok(Command::Delete { keys })
        }
        ("DEL", []) => Err(ParseError::InvalidArity {
            command: "DEL",
            expected: "<key> [more_keys...]",
        }),
        (other, _) => Err(ParseError::UnknownCommand(other.to_string())),
    }
}

pub fn is_write_command(cmd: &Command) -> bool {
    matches!(cmd, Command::Set { .. } | Command::Delete { .. })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_commands_with_slice_patterns() {
        assert_eq!(parse_command("ping"), Ok(Command::Ping(None)));
        assert_eq!(parse_command("PING hi"), Ok(Command::Ping(Some("hi".into()))));
        assert_eq!(parse_command("get session"), Ok(Command::Get { key: "session".into() }));
        assert_eq!(
            parse_command("set k v 60"),
            Ok(Command::Set {
                key: "k".into(),
                value: "v".into(),
                ttl_secs: Some(60)
            })
        );
        assert_eq!(
            parse_command("del a b c"),
            Ok(Command::Delete {
                keys: vec!["a".into(), "b".into(), "c".into()]
            })
        );
    }

    #[test]
    fn rejects_invalid_inputs_and_matches_macro_works() {
        assert_eq!(parse_command("   "), Err(ParseError::EmptyInput));
        assert_eq!(parse_command("set k v 0"), Err(ParseError::InvalidTtl("0".into())));
        assert!(matches!(parse_command("set k v"), Ok(ref c) if is_write_command(c)));
        assert!(!is_write_command(&Command::Get { key: "x".into() }));
    }
}
