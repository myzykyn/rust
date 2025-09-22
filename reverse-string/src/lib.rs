pub fn reverse(input: &str) -> String {
    //todo!("Write a function to reverse {input}");

    let mut result = String::new();
    for i in input.chars().rev() {
        result.push(i);
    }
    result
}
