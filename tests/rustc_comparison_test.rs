/// Integration tests that compare irust interpreter output against actual rustc-compiled output.
/// Each test runs the same code through both paths and asserts they produce identical output.
use irust::run_file_code_with_output;
use std::fs;
use std::process::Command;
use std::sync::{Arc, Mutex};

struct SharedWriter {
    inner: Arc<Mutex<Vec<u8>>>,
}

impl std::io::Write for SharedWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.inner.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn run_with_irust(code: &str) -> String {
    let shared = Arc::new(Mutex::new(Vec::<u8>::new()));
    let writer = SharedWriter { inner: shared.clone() };
    match run_file_code_with_output(code, Box::new(writer)) {
        Ok(_) => {}
        Err(e) => panic!("irust error: {}", e),
    }
    let bytes = shared.lock().unwrap().clone();
    String::from_utf8(bytes).unwrap()
}

fn compile_and_run_with_rustc(code: &str) -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    // Unique suffix per invocation so parallel tests don't collide.
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    let tid = std::thread::current().id();
    let unique = format!("{:?}_{}", tid, id);
    let safe: String = unique.chars().map(|c| if c.is_alphanumeric() { c } else { '_' }).collect();
    let tmp_src = format!("/tmp/irust_cmp_{}.rs", safe);
    let tmp_bin = format!("/tmp/irust_cmp_{}", safe);

    fs::write(&tmp_src, code).expect("write temp src");

    let compile = Command::new("rustc")
        .args([tmp_src.as_str(), "-o", tmp_bin.as_str()])
        .output()
        .expect("rustc not found");

    if !compile.status.success() {
        let _ = fs::remove_file(&tmp_src);
        panic!(
            "rustc compilation failed:\n{}",
            String::from_utf8_lossy(&compile.stderr)
        );
    }

    let run = Command::new(&tmp_bin)
        .output()
        .expect("failed to run compiled binary");

    let _ = fs::remove_file(&tmp_src);
    let _ = fs::remove_file(&tmp_bin);

    String::from_utf8(run.stdout).unwrap()
}

fn compare(code: &str) {
    let irust_out = run_with_irust(code);
    let rustc_out = compile_and_run_with_rustc(code);
    assert_eq!(
        irust_out, rustc_out,
        "irust and rustc outputs differ.\nirust:\n{}\nrustc:\n{}",
        irust_out, rustc_out
    );
}

// ── sample file tests ─────────────────────────────────────────────────────────

#[test]
fn compare_hello_world() {
    compare(include_str!("../samples/hello.rs"));
}

#[test]
fn compare_factorial() {
    compare(include_str!("../samples/factorial.rs"));
}

#[test]
fn compare_fibonacci() {
    compare(include_str!("../samples/fibonacci.rs"));
}

#[test]
fn compare_fizzbuzz() {
    compare(include_str!("../samples/fizzbuzz.rs"));
}

#[test]
fn compare_variables() {
    compare(include_str!("../samples/variables.rs"));
}

#[test]
fn compare_control_flow() {
    compare(include_str!("../samples/control_flow.rs"));
}

#[test]
fn compare_match_demo() {
    compare(include_str!("../samples/match_demo.rs"));
}

#[test]
fn compare_vectors() {
    compare(include_str!("../samples/vectors.rs"));
}

#[test]
fn compare_structs() {
    compare(include_str!("../samples/structs.rs"));
}

#[test]
fn compare_functions() {
    compare(include_str!("../samples/functions.rs"));
}

#[test]
fn compare_loops() {
    compare(include_str!("../samples/loops.rs"));
}

#[test]
fn compare_strings() {
    compare(include_str!("../samples/strings.rs"));
}

// ── inline comparison tests ───────────────────────────────────────────────────

#[test]
fn compare_arithmetic() {
    compare(
        r#"fn main() {
    let a = 17;
    let b = 5;
    println!("{}", a + b);
    println!("{}", a - b);
    println!("{}", a * b);
    println!("{}", a / b);
    println!("{}", a % b);
}
"#,
    );
}

#[test]
fn compare_boolean_logic() {
    compare(
        r#"fn main() {
    println!("{}", true && false);
    println!("{}", true || false);
    println!("{}", !true);
    println!("{}", 5 > 3);
    println!("{}", 5 == 5);
    println!("{}", 5 != 4);
}
"#,
    );
}

#[test]
fn compare_nested_if_else() {
    compare(
        r#"fn main() {
    let x = 42;
    if x < 0 {
        println!("negative");
    } else if x == 0 {
        println!("zero");
    } else if x < 100 {
        println!("small positive");
    } else {
        println!("large positive");
    }
}
"#,
    );
}

#[test]
fn compare_while_loop() {
    compare(
        r#"fn main() {
    let mut n = 1;
    while n <= 8 {
        println!("{}", n);
        n *= 2;
    }
}
"#,
    );
}

#[test]
fn compare_for_range() {
    compare(
        r#"fn main() {
    let mut sum = 0;
    for i in 1..=10 {
        sum += i;
    }
    println!("{}", sum);
}
"#,
    );
}

#[test]
fn compare_recursive_factorial() {
    compare(
        r#"fn factorial(n: i64) -> i64 {
    if n <= 1 {
        return 1;
    }
    return n * factorial(n - 1);
}

fn main() {
    println!("{}", factorial(10));
    println!("{}", factorial(5));
    println!("{}", factorial(0));
}
"#,
    );
}

#[test]
fn compare_multiple_functions() {
    compare(
        r#"fn square(x: i64) -> i64 {
    return x * x;
}

fn cube(x: i64) -> i64 {
    return x * square(x);
}

fn main() {
    println!("{}", square(4));
    println!("{}", cube(3));
    println!("{}", square(cube(2)));
}
"#,
    );
}

#[test]
fn compare_string_operations() {
    compare(
        r#"fn main() {
    let s = "hello world";
    println!("{}", s.len());
    println!("{}", s.to_uppercase());
    println!("{}", s.contains("world"));
    println!("{}", s.to_lowercase());
}
"#,
    );
}

#[test]
fn compare_vector_operations() {
    compare(
        r#"fn main() {
    let mut v = vec![10, 20, 30];
    v.push(40);
    v.push(50);
    println!("{}", v.len());
    for x in v {
        println!("{}", x);
    }
}
"#,
    );
}

#[test]
fn compare_match_integer() {
    compare(
        r#"fn main() {
    for i in 1..=5 {
        if i == 1 {
            println!("one");
        } else if i == 2 {
            println!("two");
        } else if i == 3 {
            println!("three");
        } else {
            println!("many");
        }
    }
}
"#,
    );
}

#[test]
fn compare_struct_basic() {
    compare(
        r#"struct Point {
    x: i64,
    y: i64,
}

fn main() {
    let p = Point { x: 3, y: 4 };
    println!("{}", p.x);
    println!("{}", p.y);
    println!("{}", p.x + p.y);
}
"#,
    );
}
