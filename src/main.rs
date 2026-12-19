use std::io;
use std::cmp::Ordering;
// use rand::Rng;

fn main() {
  println!("Enter the number!"); // 数を当ててごらん

  let secret_number = rand::random_range(1..=100);

  println!("The secret number is: {secret_number}"); // 秘密の数字は次の通り: {secret_number}

  loop {
    println!("Please input your guess."); // ほら、予想を入力してね

    let mut guess = String::new();

    io::stdin()
      .read_line(&mut guess)
      .expect("Failed to read line"); // 行の読み込みに失敗しました

    let guess: u32 = match guess.trim().parse() {
      Ok(num) => num,
      Err(_) => continue,    
    };

    println!("You guessed: {guess}"); // 次のように予想しました: {guess}

    match guess.cmp(&secret_number) {
      Ordering::Less => println!("Too small!"), // 小さすぎる!
      Ordering::Greater => println!("Too big!"), // 大きすぎる!
      Ordering::Equal => { // やったね!
        println!("You win!"),
        break;
      }
    }
  }
}
