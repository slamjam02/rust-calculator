// mod ui;

// use ui::MyApp;

fn valid_char(input: char) -> bool {
    if input.is_numeric() {return true;}
    match input {
        '+' => return true,
        '-' => return true,
        '*' => return true,
        '/' => return true,
        '(' => return true,
        ')' => return true,
        '^' => return true,
        _ => return false
    };
}

fn is_numeric_string (input: &str) -> bool {
    for character in input.chars() {
        if ! character.is_numeric() {return false};
    }
    return true;
}

fn get_char_vector(input: &str) -> Vec<char> {
    input.chars().filter(|c| !c.is_whitespace()).collect()
}

fn string_to_tokenset(input: &str) -> Vec<String>{
    let chars: Vec<char> = get_char_vector(input);
    let mut tokenSet: Vec<String> = Vec::new();
    let mut numBuffer = String::new();

    for ch in &chars {
        if !valid_char(*ch) {panic!("invalid character entered");}
        if (*ch).is_numeric() {numBuffer.push(*ch);}
        else {
            if !numBuffer.is_empty() {
                tokenSet.push(std::mem::take(&mut numBuffer));
                numBuffer = String::new();
            }
            tokenSet.push(ch.to_string());
        }
    }

    return tokenSet;
}

fn evaluate_string(input: &str) -> f32 {

    let mut result:f32 = 0.0;
    let mut tokenSet: Vec<String> = string_to_tokenset(input);

    // Infix to postfix
    for token in tokenSet {
        // println!("Token: {}", token);
        if is_numeric_string(&token) {

        } else if token.eq("(") {

        } else if token.eq(")") {

        } else {

        }
    }

    0.0
}

fn main() {
    let input: &str = "10 + (5 + 2 * 10)"; // Answer: 35
    let result: f32 = evaluate_string(input);

    println!("Result = {}", result);

}
