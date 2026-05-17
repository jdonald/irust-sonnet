struct Point {
    x: i64,
    y: i64,
}

fn distance(p: Point) -> i64 {
    return p.x * p.x + p.y * p.y;
}

fn main() {
    let p = Point { x: 3, y: 4 };
    println!("{}", p.x);
    println!("{}", p.y);
    println!("{}", distance(p));

    let mut q = Point { x: 0, y: 0 };
    q.x = 5;
    q.y = 12;
    println!("{}", q.x);
    println!("{}", q.y);
    println!("{}", distance(q));
}
