use std::vec::Vec;

/// 構文木を作る際の終端記号の列を生成する
pub struct LexicalAnalyzer {}
impl LexicalAnalyzer {
    pub fn scan(code: &str) -> Result<Vec<&str>, String> {
        let mut ret = Vec::new();
        let mut code = code;

        loop {
            let next_str = Self::skip(code)?;
            let (token, next_str) = Self::get_token(next_str)?;
            if token == "" {
                break;
            }
            code = next_str;
            ret.push(token);
        }

        Ok(ret)
    }

    /// スキップするべき文字列を全てスキップする
    /// ブロックコメントの途中で文字列が切れたらエラー
    fn skip(code: &str) -> Result<&str, String> {
        let mut idx = 0;
        if code.len() == 0 {
            return Ok(code);
        }

        if Self::should_skip_char(code.chars().nth(0).unwrap()) {
            return Self::skip(&code[1..]);
        }

        if code.len() >= 2 && code.starts_with("/*") {
            idx += 2;
            loop {
                if &code[idx..idx + 2] == "*/" {
                    return Self::skip(&code[idx + 2..]);
                }

                if idx >= code.len() {
                    return Err("[LexicalParser] Scanning have reached EOF in block comment".into());
                }
                idx += 1;
            }
        }

        return Ok(&code[idx..]);
    }

    fn get_token(code: &str) -> Result<(&str, &str), String> {
        let mut idx = 0;
        let mut scan_state = ScanningState::Default;
        if code.len() == 0 {
            return Ok(("", code));
        }

        loop {
            match scan_state {
                ScanningState::Default => match &code[idx..idx + 1] {
                    "\"" => {
                        scan_state = ScanningState::InStringLiteral;
                        idx += 1;
                    }
                    c @ ("." | "{" | "}" | "(" | ")" | ";" | "+" | "-" | "^" | "/") => {
                        return Ok((c, &code[idx + 1..]));
                    }
                    _ => {
                        scan_state = ScanningState::InOtherToken;
                        idx += 1;
                    }
                },
                ScanningState::InStringLiteral => {
                    if idx >= code.len() {
                        return Err(
                            "[LexicalAnalyzer] Scan has reached EOF in string literal".to_string()
                        );
                    }
                    match &code[idx..idx + 1] {
                        "\"" => {
                            return Ok((&code[..idx + 1], &code[idx + 1..]));
                        }
                        _ => {
                            idx += 1;
                        }
                    }
                }
                ScanningState::InOtherToken => {
                    if idx >= code.len() {
                        return Ok((&code[..idx], &code[idx..]));
                    }
                    if Self::is_token_char(code[idx..idx + 1].chars().nth(0).unwrap()) {
                        idx += 1;
                    } else {
                        return Ok((&code[..idx], &code[idx..]));
                    }
                }
            }
        }
    }

    fn is_token_char(data: char) -> bool {
        data.is_ascii_digit() || data.is_ascii_alphabetic() || data == '_'
    }

    fn should_skip_char(data: char) -> bool {
        " \t\n\r".contains(data)
    }
}

enum ScanningState {
    Default,
    InOtherToken,
    InStringLiteral,
}

#[test]
fn normal_pattern() {
    let ret = LexicalAnalyzer::scan("import test.test;\nint main() {}\n");
    assert!(
        ret.unwrap() == vec!["import", "test", ".", "test", ";", "int", "main", "(", ")", "{", "}"]
    );
}

#[test]
fn test_with_structure_pattern() {
    let ret = LexicalAnalyzer::scan("\"string-riteral\" /* comment test */");
    assert!(ret.unwrap() == vec!["\"string-riteral\""]);
}
