fn main() {
    let s = "hello";
    println!("{}", s);
    println!("{}", s.to_uppercase());
    println!("{}", s.len());

    let t = "world";
    let combined = format!("{} {}", s, t);
    println!("{}", combined);

    let greeting = "Hello, World!";
    println!("{}", greeting.to_lowercase());
    println!("{}", greeting.contains("World"));
    println!("{}", greeting.starts_with("Hello"));
    println!("{}", greeting.ends_with("!"));

    let replaced = greeting.replace("World", "Rust");
    println!("{}", replaced);
}
