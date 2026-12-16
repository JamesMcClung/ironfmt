/// Adds things.
pub fn add(a: u32, b: u32) -> u32 {
    let sum = a + b;

    sum
}

fn call() {
    add(1, 2);
    add(add(1, 2), 3);
}
