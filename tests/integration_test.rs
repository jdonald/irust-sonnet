use std::io::Cursor;
use irust::{run_code_with_output, run_file_code_with_output};

fn run_and_capture(code: &str) -> String {
    let buf: Vec<u8> = Vec::new();
    let cursor = Cursor::new(buf);
    let output = Box::new(cursor);

    // We need a way to get the bytes back after running
    // Use a shared buffer approach
    let shared = std::sync::Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
    let shared_clone = shared.clone();

    struct SharedWriter {
        inner: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
    }

    impl std::io::Write for SharedWriter {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.inner.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }

    let writer = SharedWriter { inner: shared_clone };
    let _ = output; // drop unused cursor
    match run_code_with_output(code, Box::new(writer)) {
        Ok(_) => {}
        Err(e) => panic!("Interpreter error: {}", e),
    }

    let bytes = shared.lock().unwrap().clone();
    String::from_utf8(bytes).unwrap()
}

#[test]
fn test_variable_assignment_and_arithmetic() {
    let output = run_and_capture(r#"
        let x = 10;
        let y = 20;
        let z = x + y;
        println!("{}", z);
    "#);
    assert_eq!(output.trim(), "30");
}

#[test]
fn test_arithmetic_operations() {
    let output = run_and_capture(r#"
        let a = 15;
        let b = 4;
        println!("{}", a + b);
        println!("{}", a - b);
        println!("{}", a * b);
        println!("{}", a / b);
        println!("{}", a % b);
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines[0], "19");
    assert_eq!(lines[1], "11");
    assert_eq!(lines[2], "60");
    assert_eq!(lines[3], "3");
    assert_eq!(lines[4], "3");
}

#[test]
fn test_if_else() {
    let output = run_and_capture(r#"
        let x = 10;
        if x > 5 {
            println!("greater");
        } else {
            println!("lesser");
        }
    "#);
    assert_eq!(output.trim(), "greater");
}

#[test]
fn test_if_else_false_branch() {
    let output = run_and_capture(r#"
        let x = 3;
        if x > 5 {
            println!("greater");
        } else {
            println!("lesser");
        }
    "#);
    assert_eq!(output.trim(), "lesser");
}

#[test]
fn test_if_else_if() {
    let output = run_and_capture(r#"
        let x = 5;
        if x > 10 {
            println!("big");
        } else if x > 3 {
            println!("medium");
        } else {
            println!("small");
        }
    "#);
    assert_eq!(output.trim(), "medium");
}

#[test]
fn test_while_loop() {
    let output = run_and_capture(r#"
        let mut i = 0;
        while i < 5 {
            println!("{}", i);
            i += 1;
        }
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines, vec!["0", "1", "2", "3", "4"]);
}

#[test]
fn test_for_loop_range() {
    let output = run_and_capture(r#"
        for i in 0..5 {
            println!("{}", i);
        }
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines, vec!["0", "1", "2", "3", "4"]);
}

#[test]
fn test_for_loop_inclusive_range() {
    let output = run_and_capture(r#"
        for i in 1..=3 {
            println!("{}", i);
        }
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines, vec!["1", "2", "3"]);
}

#[test]
fn test_functions() {
    let output = run_and_capture(r#"
        fn add(a: i64, b: i64) -> i64 {
            return a + b;
        }
        let result = add(3, 4);
        println!("{}", result);
    "#);
    assert_eq!(output.trim(), "7");
}

#[test]
fn test_function_no_explicit_return() {
    let output = run_and_capture(r#"
        fn square(x: i64) -> i64 {
            x * x
        }
        println!("{}", square(5));
    "#);
    assert_eq!(output.trim(), "25");
}

#[test]
fn test_recursive_fibonacci() {
    let output = run_and_capture(r#"
        fn fib(n: i64) -> i64 {
            if n <= 1 {
                return n;
            }
            return fib(n - 1) + fib(n - 2);
        }
        println!("{}", fib(0));
        println!("{}", fib(1));
        println!("{}", fib(5));
        println!("{}", fib(10));
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines[0], "0");
    assert_eq!(lines[1], "1");
    assert_eq!(lines[2], "5");
    assert_eq!(lines[3], "55");
}

#[test]
fn test_match_integer() {
    let output = run_and_capture(r#"
        let x = 2;
        match x {
            1 => println!("one"),
            2 => println!("two"),
            3 => println!("three"),
            _ => println!("other"),
        }
    "#);
    assert_eq!(output.trim(), "two");
}

#[test]
fn test_match_wildcard() {
    let output = run_and_capture(r#"
        let x = 99;
        match x {
            1 => println!("one"),
            _ => println!("other"),
        }
    "#);
    assert_eq!(output.trim(), "other");
}

#[test]
fn test_match_range() {
    let output = run_and_capture(r#"
        let x = 7;
        match x {
            1..=5 => println!("low"),
            6..=10 => println!("mid"),
            _ => println!("high"),
        }
    "#);
    assert_eq!(output.trim(), "mid");
}

#[test]
fn test_match_string() {
    let output = run_and_capture(r#"
        let s = "hello";
        match s {
            "hello" => println!("greeting"),
            "bye" => println!("farewell"),
            _ => println!("unknown"),
        }
    "#);
    assert_eq!(output.trim(), "greeting");
}

#[test]
fn test_vectors() {
    let output = run_and_capture(r#"
        let mut v = vec![1, 2, 3];
        println!("{}", v.len());
        v.push(4);
        println!("{}", v.len());
        println!("{}", v[0]);
        println!("{}", v[3]);
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines[0], "3");
    assert_eq!(lines[1], "4");
    assert_eq!(lines[2], "1");
    assert_eq!(lines[3], "4");
}

#[test]
fn test_vector_for_loop() {
    let output = run_and_capture(r#"
        let v = vec![10, 20, 30];
        for x in v {
            println!("{}", x);
        }
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines, vec!["10", "20", "30"]);
}

#[test]
fn test_vector_contains() {
    let output = run_and_capture(r#"
        let v = vec![1, 2, 3, 4, 5];
        println!("{}", v.contains(3));
        println!("{}", v.contains(6));
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines[0], "true");
    assert_eq!(lines[1], "false");
}

#[test]
fn test_structs() {
    let output = run_and_capture(r#"
        struct Point {
            x: i64,
            y: i64,
        }
        let p = Point { x: 3, y: 4 };
        println!("{}", p.x);
        println!("{}", p.y);
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines[0], "3");
    assert_eq!(lines[1], "4");
}

#[test]
fn test_struct_field_update() {
    let output = run_and_capture(r#"
        struct Counter {
            value: i64,
        }
        let mut c = Counter { value: 0 };
        c.value = 42;
        println!("{}", c.value);
    "#);
    assert_eq!(output.trim(), "42");
}

#[test]
fn test_string_operations() {
    let output = run_and_capture(r#"
        let s = "Hello, World!";
        println!("{}", s.len());
        println!("{}", s.to_uppercase());
        println!("{}", s.to_lowercase());
        println!("{}", s.contains("World"));
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines[0], "13");
    assert_eq!(lines[1], "HELLO, WORLD!");
    assert_eq!(lines[2], "hello, world!");
    assert_eq!(lines[3], "true");
}

#[test]
fn test_boolean_logic() {
    let output = run_and_capture(r#"
        let a = true;
        let b = false;
        println!("{}", a && b);
        println!("{}", a || b);
        println!("{}", !a);
        println!("{}", !b);
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines[0], "false");
    assert_eq!(lines[1], "true");
    assert_eq!(lines[2], "false");
    assert_eq!(lines[3], "true");
}

#[test]
fn test_nested_functions() {
    let output = run_and_capture(r#"
        fn multiply(a: i64, b: i64) -> i64 {
            return a * b;
        }
        fn square(x: i64) -> i64 {
            return multiply(x, x);
        }
        println!("{}", square(6));
    "#);
    assert_eq!(output.trim(), "36");
}

#[test]
fn test_comments() {
    let output = run_and_capture(r#"
        // This is a comment
        let x = 42; // inline comment
        println!("{}", x);
    "#);
    assert_eq!(output.trim(), "42");
}

#[test]
fn test_compound_assignment() {
    let output = run_and_capture(r#"
        let mut x = 10;
        x += 5;
        println!("{}", x);
        x -= 3;
        println!("{}", x);
        x *= 2;
        println!("{}", x);
        x /= 4;
        println!("{}", x);
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines[0], "15");
    assert_eq!(lines[1], "12");
    assert_eq!(lines[2], "24");
    assert_eq!(lines[3], "6");
}

#[test]
fn test_println_multiple_args() {
    let output = run_and_capture(r#"
        let name = "World";
        let num = 42;
        println!("Hello, {}! The answer is {}.", name, num);
    "#);
    assert_eq!(output.trim(), "Hello, World! The answer is 42.");
}

#[test]
fn test_nested_if_in_function() {
    let output = run_and_capture(r#"
        fn classify(n: i64) -> i64 {
            if n < 0 {
                return -1;
            } else if n == 0 {
                return 0;
            } else {
                return 1;
            }
        }
        println!("{}", classify(-5));
        println!("{}", classify(0));
        println!("{}", classify(7));
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines[0], "-1");
    assert_eq!(lines[1], "0");
    assert_eq!(lines[2], "1");
}

#[test]
fn test_break_in_while() {
    let output = run_and_capture(r#"
        let mut i = 0;
        while true {
            if i >= 3 {
                break;
            }
            println!("{}", i);
            i += 1;
        }
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines, vec!["0", "1", "2"]);
}

#[test]
fn test_factorial() {
    let output = run_and_capture(r#"
        fn factorial(n: i64) -> i64 {
            if n <= 1 {
                return 1;
            }
            return n * factorial(n - 1);
        }
        println!("{}", factorial(5));
        println!("{}", factorial(10));
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines[0], "120");
    assert_eq!(lines[1], "3628800");
}

#[test]
fn test_string_concatenation() {
    let output = run_and_capture(r#"
        let a = "Hello";
        let b = ", ";
        let c = "World!";
        let result = a + b + c;
        println!("{}", result);
    "#);
    assert_eq!(output.trim(), "Hello, World!");
}

#[test]
fn test_vector_pop() {
    let output = run_and_capture(r#"
        let mut v = vec![1, 2, 3];
        let popped = v.pop();
        println!("{}", popped);
        println!("{}", v.len());
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines[0], "3");
    assert_eq!(lines[1], "2");
}

#[test]
fn test_match_boolean() {
    let output = run_and_capture(r#"
        let b = true;
        match b {
            true => println!("yes"),
            false => println!("no"),
        }
    "#);
    assert_eq!(output.trim(), "yes");
}

#[test]
fn test_scope() {
    let output = run_and_capture(r#"
        let x = 1;
        {
            let x = 2;
            println!("{}", x);
        }
        println!("{}", x);
    "#);
    let lines: Vec<&str> = output.trim().lines().collect();
    assert_eq!(lines[0], "2");
    assert_eq!(lines[1], "1");
}

#[test]
fn test_float_arithmetic() {
    let output = run_and_capture(r#"
        let a = 3.14;
        let b = 2.0;
        println!("{}", a + b);
    "#);
    assert_eq!(output.trim(), "5.140000000000001");
}

#[test]
fn test_format_macro() {
    let output = run_and_capture(r#"
        let s = format!("x = {}", 42);
        println!("{}", s);
    "#);
    assert_eq!(output.trim(), "x = 42");
}

// ============================================================
// Helpers for comparing irust vs rustc output
// ============================================================

/// Run code through the irust interpreter (file-mode: defines functions then calls main).
fn run_with_irust(code: &str) -> String {
    struct SharedWriter {
        inner: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
    }
    impl std::io::Write for SharedWriter {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.inner.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }

    let shared = std::sync::Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
    let writer = SharedWriter { inner: shared.clone() };
    match run_file_code_with_output(code, Box::new(writer)) {
        Ok(_) => {}
        Err(e) => panic!("irust error: {}", e),
    }
    let bytes = shared.lock().unwrap().clone();
    String::from_utf8(bytes).unwrap()
}

/// Compile code with rustc and run the resulting binary, capturing stdout.
/// Uses a unique temp file per call (based on thread id + timestamp) to avoid race conditions.
fn compile_and_run_with_rustc(code: &str) -> String {
    use std::process::Command;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let thread_id = format!("{:?}", std::thread::current().id())
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>();
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    let unique = format!("{}_{}", thread_id, ts);

    let src_path = format!("/tmp/irust_rustc_{}.rs", unique);
    let bin_path = format!("/tmp/irust_rustc_{}_bin", unique);

    fs::write(&src_path, code).expect("Failed to write temp source file");

    let compile = Command::new("rustc")
        .args([src_path.as_str(), "-o", bin_path.as_str()])
        .output()
        .expect("Failed to invoke rustc");

    if !compile.status.success() {
        let _ = fs::remove_file(&src_path);
        let stderr = String::from_utf8_lossy(&compile.stderr);
        panic!("rustc compilation failed:\n{}", stderr);
    }

    let run = Command::new(&bin_path)
        .output()
        .expect("Failed to run compiled binary");

    let _ = fs::remove_file(&src_path);
    let _ = fs::remove_file(&bin_path);

    String::from_utf8(run.stdout).expect("Binary output was not valid UTF-8")
}

/// Assert that irust and rustc produce the same output for a given program.
fn compare_with_rustc(code: &str) {
    let irust_output = run_with_irust(code);
    let rustc_output = compile_and_run_with_rustc(code);
    assert_eq!(
        irust_output, rustc_output,
        "irust and rustc outputs differ.\nirust:\n{}\nrustc:\n{}",
        irust_output, rustc_output
    );
}

// ============================================================
// irust vs rustc comparison tests using the sample programs
// ============================================================

#[test]
fn test_rustc_cmp_hello() {
    compare_with_rustc(include_str!("../samples/hello.rs"));
}

#[test]
fn test_rustc_cmp_factorial() {
    compare_with_rustc(include_str!("../samples/factorial.rs"));
}

#[test]
fn test_rustc_cmp_fibonacci() {
    compare_with_rustc(include_str!("../samples/fibonacci.rs"));
}

#[test]
fn test_rustc_cmp_fizzbuzz() {
    compare_with_rustc(include_str!("../samples/fizzbuzz.rs"));
}

#[test]
fn test_rustc_cmp_variables() {
    compare_with_rustc(include_str!("../samples/variables.rs"));
}

#[test]
fn test_rustc_cmp_control_flow() {
    compare_with_rustc(include_str!("../samples/control_flow.rs"));
}

#[test]
fn test_rustc_cmp_match_demo() {
    compare_with_rustc(include_str!("../samples/match_demo.rs"));
}

#[test]
fn test_rustc_cmp_loops() {
    compare_with_rustc(include_str!("../samples/loops.rs"));
}

#[test]
fn test_rustc_cmp_strings() {
    compare_with_rustc(include_str!("../samples/strings.rs"));
}

#[test]
fn test_rustc_cmp_functions() {
    compare_with_rustc(include_str!("../samples/functions.rs"));
}

#[test]
fn test_rustc_cmp_vectors() {
    compare_with_rustc(include_str!("../samples/vectors.rs"));
}

#[test]
fn test_rustc_cmp_structs() {
    compare_with_rustc(include_str!("../samples/structs.rs"));
}

#[test]
fn test_rustc_cmp_hello_inline() {
    compare_with_rustc(r#"fn main() {
    println!("Hello, world!");
}"#);
}

#[test]
fn test_rustc_cmp_fizzbuzz_inline() {
    compare_with_rustc(r#"fn main() {
    for i in 1..=20 {
        if i % 15 == 0 {
            println!("FizzBuzz");
        } else if i % 3 == 0 {
            println!("Fizz");
        } else if i % 5 == 0 {
            println!("Buzz");
        } else {
            println!("{}", i);
        }
    }
}"#);
}

#[test]
fn test_rustc_cmp_factorial_inline() {
    compare_with_rustc(r#"fn factorial(n: i64) -> i64 {
    if n <= 1 {
        return 1;
    }
    return n * factorial(n - 1);
}
fn main() {
    println!("{}", factorial(1));
    println!("{}", factorial(5));
    println!("{}", factorial(10));
}"#);
}

#[test]
fn test_rustc_cmp_arithmetic_inline() {
    compare_with_rustc(r#"fn main() {
    let x = 10;
    let y = 3;
    println!("{}", x + y);
    println!("{}", x - y);
    println!("{}", x * y);
    println!("{}", x / y);
    println!("{}", x % y);
}"#);
}

#[test]
fn test_rustc_cmp_string_ops_inline() {
    compare_with_rustc(r#"fn main() {
    let s = "hello";
    println!("{}", s.to_uppercase());
    println!("{}", s.len());
    println!("{}", s.contains("ell"));
    println!("{}", s.starts_with("hel"));
    println!("{}", s.ends_with("llo"));
}"#);
}

#[test]
fn test_rustc_cmp_while_loop_inline() {
    compare_with_rustc(r#"fn main() {
    let mut i = 0;
    while i < 5 {
        println!("{}", i);
        i += 1;
    }
}"#);
}

#[test]
fn test_rustc_cmp_for_range_inline() {
    compare_with_rustc(r#"fn main() {
    let mut sum = 0;
    for i in 1..=10 {
        sum += i;
    }
    println!("{}", sum);
}"#);
}
