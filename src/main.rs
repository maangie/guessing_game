use std::io;
use std::cmp::Ordering;

/// 入力文字列を符号なし整数として解析します。
///
/// # 引数
/// * `input` - 数値に変換する入力文字列。
///
/// # 戻り値
/// 解析できた場合は数値を、できない場合は `None` を返します。
fn parse_guess(input: &str) -> Option<u32> {
  input.trim().parse().ok()
}

/// 予想した数字と正解の大小関係を返します。
///
/// # 引数
/// * `secret_number` - 正解の数字。
/// * `guess` - プレイヤーが予想した数字。
///
/// # 戻り値
/// 予想が小さい場合は `Less`、等しい場合は `Equal`、大きい場合は `Greater` を返します。
fn compare_guess(secret_number: u32, guess: u32) -> Ordering {
  guess.cmp(&secret_number)
}

fn main() {
  println!("Enter the number!"); // 数を当ててごらん

  let secret_number = rand::random_range(1..=100);

  loop {
    println!("Please input your guess."); // ほら、予想を入力してね

    let mut guess = String::new();

    io::stdin()
      .read_line(&mut guess)
      .expect("Failed to read line"); // 行の読み込みに失敗しました

    let guess: u32 = match parse_guess(&guess) {
      Some(num) => num,
      None => continue,
    };

    println!("You guessed: {guess}"); // 次のように予想しました: {guess}

    match compare_guess(secret_number, guess) {
      Ordering::Less => println!("Too small!"), // 小さすぎる!
      Ordering::Greater => println!("Too big!"), // 大きすぎる!
      Ordering::Equal => { // やったね!
        println!("You win!");
        break;
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::{compare_guess, parse_guess, Ordering};

  /// 前後の空白を除いて数値を解析できることを確認します。
  #[test]
  fn parse_guess_accepts_integer_with_whitespace() {
    assert_eq!(parse_guess(" 42\n"), Some(42));
  }

  /// 数値にできない文字列や範囲外の数値を拒否することを確認します。
  #[test]
  fn parse_guess_rejects_invalid_or_overflowing_input() {
    assert_eq!(parse_guess("abc"), None);
    assert_eq!(parse_guess("-1"), None);
    assert_eq!(parse_guess("4294967296"), None);
  }

  /// 正解より小さい予想を `Less` と判定することを確認します。
  #[test]
  fn compare_guess_reports_less() {
    assert_eq!(compare_guess(50, 49), Ordering::Less);
  }

  /// 正解と同じ予想を `Equal` と判定することを確認します。
  #[test]
  fn compare_guess_reports_equal() {
    assert_eq!(compare_guess(50, 50), Ordering::Equal);
  }

  /// 正解より大きい予想を `Greater` と判定することを確認します。
  #[test]
  fn compare_guess_reports_greater() {
    assert_eq!(compare_guess(50, 51), Ordering::Greater);
  }
}
