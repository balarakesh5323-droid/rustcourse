use advanced_pattern_matching::{is_write_command, parse_command};

fn main() {
    println!("== Lesson 28: Advanced Pattern Matching & Destructuring ==");
    for line in ["PING", "GET user:1", "SET user:1 alice 300", "DEL a b", "SET bad val 999999"] {
        match parse_command(line) {
            Ok(cmd) => println!("  {line:?} -> {cmd:?} (write={})", is_write_command(&cmd)),
            Err(err) => println!("  {line:?} -> ERR: {err:?}"),
        }
    }
}
