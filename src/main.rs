use std::io;
fn main() {
    let  n = loop {
        println!("Hewwo! (◕‿◕✿) C-could you pwease enter a n-nyumber for me? *wiggles tail expectantly* (´｡• ᵕ •｡`)");
        let mut n = String::new();
        io::stdin()
            .read_line(&mut n)
            .expect("Failed to read Input");
        match n.trim().parse::<u128>(){
            Ok(num) => {
                break num;
            },
            Err(_) => {
                println!("Oopsie woopsie! (⋟﹏⋞) dat's nyot a nyumber, b-baka! *bonks you with error message* (｡•́︿•̀｡)");
                continue;
            },
        };
    };
    let result = fibonacci(n);
    println!("Nyaa~! The {n}th Fibonyacci nyumber is {result} *nuzzles calculator* (｡♡‿♡｡) so sugoi desu~! OwO")
}


fn fibonacci(n: u128) -> u128 {
    match n {
        0 | 1 => n,
        _ => {
            let mut a = 0;
            let mut b = 1;
            for _ in 2..=n {
                let temp = b;
                b = a + b;
                a = temp;
            }
            b
        }
    }
}