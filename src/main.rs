fn greeting(name: &str) -> String {
    format!("Hello, {name}!")
}

fn main() {
    println!("{}", greeting("Rustomatic"));
}

#[cfg(test)]
mod tests {
    use super::greeting;

    #[test]
    fn formats_greeting() {
        assert_eq!(greeting("Rust"), "Hello, Rust!");
    }
}
