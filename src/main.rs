use std::io::{self, BufRead, Write};

mod lexer;
mod parser;
mod interpreter;

use lexer::Lexer;
use parser::Parser;
use interpreter::{Interpreter, Value};

fn run_code(code: &str, interp: &mut Interpreter) -> Result<Value, String> {
    let mut lexer = Lexer::new(code);
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens);
    let stmts = parser.parse_program()?;
    interp.run_program(&stmts)
}

fn run_file(path: &str) {
    let code = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Cannot read file '{}': {}", path, e);
            std::process::exit(1);
        }
    };
    let mut interp = Interpreter::new(Box::new(io::stdout()));
    match run_code(&code, &mut interp) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
    // If a main() function was defined, call it automatically (Rust file semantics)
    if interp.env.get("main").is_some() {
        match run_code("main()", &mut interp) {
            Ok(_) => {}
            Err(e) => {
                eprintln!("Error running main: {}", e);
                std::process::exit(1);
            }
        }
    }
}

fn repl() {
    let stdin = io::stdin();
    let mut interp = Interpreter::new(Box::new(io::stdout()));
    let mut buffer = String::new();
    let mut brace_depth: i32 = 0;

    println!("irust REPL - type ':quit' or ':q' to exit");
    print!("irust> ");
    io::stdout().flush().unwrap();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };

        let trimmed = line.trim();
        if trimmed == ":quit" || trimmed == ":q" {
            println!("Goodbye!");
            break;
        }

        // Track brace depth for multi-line input
        for ch in line.chars() {
            match ch {
                '{' => brace_depth += 1,
                '}' => brace_depth -= 1,
                _ => {}
            }
        }

        if !buffer.is_empty() {
            buffer.push('\n');
        }
        buffer.push_str(&line);

        if brace_depth <= 0 && !buffer.trim().is_empty() {
            brace_depth = 0;
            let code = buffer.clone();
            buffer.clear();

            match run_code(&code, &mut interp) {
                Ok(val) => {
                    if !matches!(val, Value::Unit) {
                        println!("{}", val);
                    }
                }
                Err(e) => eprintln!("Error: {}", e),
            }

            print!("irust> ");
        } else if brace_depth > 0 {
            print!("... ");
        } else {
            print!("irust> ");
        }
        io::stdout().flush().unwrap();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        run_file(&args[1]);
    } else {
        repl();
    }
}
