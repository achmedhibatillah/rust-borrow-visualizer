pub fn info<'a>() -> &'a str {
    "This is a tool for visualizing borrows in Rust. Developed by Achmed Hibatillah."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_info() {
        let info: &str = info();
        println!("{}", info);
    }
}
