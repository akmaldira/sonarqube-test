/// Adds two integers and returns the result.
fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Formats a greeting message for the given name.
fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

fn main() {
    println!("{}", greet("auxm"));
    println!("2 + 3 = {}", add(2, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn test_greet() {
        assert_eq!(greet("auxm"), "Hello, auxm!");
    }
}
