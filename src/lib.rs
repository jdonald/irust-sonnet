pub mod lexer;
pub mod parser;
pub mod interpreter;

use lexer::Lexer;
use parser::Parser;
use interpreter::{Interpreter, Value};

pub fn run_code_with_output(code: &str, output: Box<dyn std::io::Write>) -> Result<Value, String> {
    let mut lexer = Lexer::new(code);
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens);
    let stmts = parser.parse_program()?;
    let mut interp = Interpreter::new(output);
    interp.run_program(&stmts)
}

/// Run a file's code: parse + execute all top-level statements, then call main() if defined.
pub fn run_file_code_with_output(code: &str, output: Box<dyn std::io::Write>) -> Result<(), String> {
    let mut lexer = Lexer::new(code);
    let tokens = lexer.tokenize();
    let mut parser = Parser::new(tokens);
    let stmts = parser.parse_program()?;
    let mut interp = Interpreter::new(output);
    interp.run_program(&stmts)?;
    // Call main() if defined
    if interp.env.get("main").is_some() {
        let mut lexer2 = Lexer::new("main()");
        let tokens2 = lexer2.tokenize();
        let mut parser2 = Parser::new(tokens2);
        let stmts2 = parser2.parse_program()?;
        interp.run_program(&stmts2)?;
    }
    Ok(())
}

pub fn run_code(code: &str) {
    let output = Box::new(std::io::stdout());
    match run_code_with_output(code, output) {
        Ok(_) => {}
        Err(e) => eprintln!("Error: {}", e),
    }
}
