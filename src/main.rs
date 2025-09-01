use std::io::Write;

const RESET  : &str = "\x1b[0m";
const BOLD   : &str = "\x1b[1m";
const MAGENTA: &str = "\x1b[38;2;255;0;255m"  ; // #f0f

fn main() {
    println!("{MAGENTA}Hello, {BOLD}world!{RESET}");
    
    print!("Enter a string: ");
    std::io::stdout().flush().unwrap();
    let mut buffer = String::new();
    std::io::stdin().read_line(&mut buffer).unwrap();
    println!("You entered {}", buffer);
}
