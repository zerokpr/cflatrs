extern crate regex;

use crate::token::Token;
use regex::Regex;
use std::vec::Vec;

/// 構文木を作る際の終端記号の列を生成する
/// あくまで列を生成するのみで、メタデータの付与などは行わない。
pub struct Lexer {
	identifier_reg: Regex,
	integer_reg: Regex,
}
impl Lexer {
	pub fn new() -> Self {
		Self {
			identifier_reg: Regex::new(r"([a-z]|[A-Z]|_)([a-z]|[A-Z]|\d)*")
				.unwrap(),
			integer_reg: Regex::new(
				r"([1-9][0-9]*U?L?)|(0(x|X)([0-9]|[a-f]|[A-F])+U?L?)|(0[0-7]*U?L?)",
			)
			.unwrap(),
		}
	}

	/// スキャン（字句解析）を実行する本体
	pub fn scan(&self, code: &str) -> Result<Vec<Token>, String> {
		let mut ret = Vec::new();
		let mut code = code;

		loop {
			let next_str = self.skip(code)?;
			let (token, next_str) = self.get_token(next_str)?;
			match token {
				Some(token) => {
					code = next_str;
					ret.push(token);
				}
				None => {
					break;
				}
			}
		}

		Ok(ret)
	}

	/// スキップするべき文字列を全てスキップする
	/// ブロックコメントの途中で文字列が切れたらエラー
	fn skip<'a>(&self, code: &'a str) -> Result<&'a str, String> {
		let mut idx = 0;
		if code.len() == 0 {
			return Ok(code);
		}

		if Self::should_skip_char(code.chars().nth(0).unwrap()) {
			return self.skip(&code[1..]);
		}

		// ブロックコメントのスキップ
		if code.len() >= 2 && code.starts_with("/*") {
			idx += 2;
			loop {
				if &code[idx..idx + 2] == "*/" {
					return self.skip(&code[idx + 2..]);
				}

				if idx >= code.len() {
					return Err("[LexicalParser] Scanning have reached EOF in block comment".into());
				}
				idx += 1;
			}
		}

		return Ok(&code[idx..]);
	}

	fn get_token<'a>(
		&self,
		code: &'a str,
	) -> Result<(Option<Token>, &'a str), String> {
		if code.len() == 0 {
			return Ok((None, code));
		}

		if let Some((token, rest)) = self.scan_identifier_or_rsvd_token(code) {
			return Ok((Some(token), rest));
		}

		if let Some((token, rest)) = self.scan_symbol(code) {
			return Ok((Some(token), rest));
		}

		// C♭においては小数は扱わず、整数のみスキャンしている
		if let Some((token, rest)) = self.scan_integer(code) {
			return Ok((Some(token), rest));
		}

		if let Some((token, rest)) = self.scan_string_literal(code)? {
			return Ok((Some(token), rest));
		}

		return Err("[Lexer] invalid token.".to_string());
	}

	fn should_skip_char(data: char) -> bool {
		" \t\n\r".contains(data)
	}

	fn scan_symbol<'a>(&self, code: &'a str) -> Option<(Token, &'a str)> {
		// ==と=のような最初の１文字が同じ記号については長い順に並べておかないと、本来==がマッチするべき場面で=がマッチしてしまい壊れるので注意
		let symbols = vec![
			"(", ")", "{", "}", "[", "]", ".", ";", "==", "=", "<=", "<", ">=",
			">", "+", "-", "*", "/",
		];
		for symbol in symbols {
			if let Some(rest) = code.strip_prefix(symbol) {
				return Some((
					self.try_get_symbol_token(symbol).unwrap(), // ここは整合しないと困るのでunwrap
					rest,
				));
			}
		}
		None
	}

	fn scan_identifier_or_rsvd_token<'a>(
		&self,
		code: &'a str,
	) -> Option<(Token, &'a str)> {
		// Identifierかどうか確認
		// identifierと他の予約語が被る可能性があるので、identifierを先にチェックしてその後予約語になっていないか確認する
		// 予約語でなければIdentifierで一旦OK
		match self.get_identifier(code) {
			Some(identifier) => {
				if let Some(reserved_token) =
					self.try_get_rsvd_token(identifier)
				{
					Some((reserved_token, &code[identifier.len()..]))
				} else {
					Some((
						Token::Identifier(identifier.to_string()),
						&code[identifier.len()..],
					))
				}
			}
			None => None,
		}
	}

	fn scan_integer<'a>(&self, code: &'a str) -> Option<(Token, &'a str)> {
		// その内ここの正規表現は普通に手書きDFAで何とかしたい
		let res = self.integer_reg.find(code);
		match res {
			Some(match_span) => {
				if match_span.start() != 0 {
					return None;
				}
				Some((
					Token::IntegerLiteral(
						(&code[match_span.start()..match_span.end()])
							.to_string(),
					),
					&code[match_span.end()..],
				))
			}
			None => None,
		}
	}

	fn scan_string_literal<'a>(
		&self,
		code: &'a str,
	) -> Result<Option<(Token, &'a str)>, String> {
		if code.starts_with("\"") {
			let mut idx = 1;
			loop {
				if (&code[idx..]).starts_with("\"") {
					return Ok(Some((
						Token::StringLiteral((&code[..idx + 1]).to_string()),
						&code[idx + 1..],
					)));
				}
				if (&code[idx..]).starts_with("\\") {
					idx += 1;
				}
				idx += 1;

				if idx >= code.len() {
					return Err(
						"[Lexer] Close delimiter required in string literal."
							.to_string(),
					);
				}
			}
		}

		Ok(None)
	}

	/// data先頭から出来るだけ長く文字列を読み、識別子の文字列を取得する
	fn get_identifier<'a>(&self, data: &'a str) -> Option<&'a str> {
		let res = self.identifier_reg.find(data);
		match res {
			Some(res) => {
				if res.start() != 0 {
					None
				} else {
					Some(&data[..res.end()])
				}
			}
			None => None,
		}
	}

	fn try_get_symbol_token(&self, token: &str) -> Option<Token> {
		let ret = match token {
			"(" => Token::OpenParen,
			")" => Token::CloseParen,
			"{" => Token::OpenBrace,
			"}" => Token::CloseBrace,
			"[" => Token::OpenBracket,
			"]" => Token::CloseBracket,
			"." => Token::Dot,
			";" => Token::Semicolon,

			"=" => Token::Eq,
			"==" => Token::EqEq,
			"<" => Token::Lt,
			"<=" => Token::Le,
			">" => Token::Gt,
			">=" => Token::Ge,

			"+" => Token::Plus,
			"-" => Token::Minus,
			"*" => Token::Star,
			"/" => Token::Slash,

			_ => return None,
		};

		Some(ret)
	}

	fn try_get_rsvd_token(&self, token: &str) -> Option<Token> {
		let ret = match token {
			"void" => Token::Void,
			"char" => Token::Char,
			"short" => Token::Short,
			"int" => Token::Int,
			"long" => Token::Long,
			"struct" => Token::Struct,
			"union" => Token::Union,
			"enum" => Token::Enum,
			"static" => Token::Static,
			"extern" => Token::Extern,
			"const" => Token::Const,
			"signed" => Token::Signed,
			"unsigned" => Token::Unsigned,
			"if" => Token::If,
			"else" => Token::Else,
			"switch" => Token::Switch,
			"case" => Token::Case,
			"default" => Token::Default,
			"while" => Token::While,
			"do" => Token::Do,
			"for" => Token::For,
			"return" => Token::Return,
			"break" => Token::Break,
			"continue" => Token::Continue,
			"goto" => Token::Goto,
			"typedef" => Token::Typedef,
			"import" => Token::Import,
			"sizeof" => Token::Sizeof,
			_ => return None,
		};
		Some(ret)
	}
}

#[test]
fn normal_pattern() {
	let lexer = Lexer::new();
	let ret = lexer.scan("import test.test;\nint main() { int a = 5; }\n");

	assert!(
		ret.unwrap()
			== vec![
				Token::Import,
				Token::Identifier("test".to_string()),
				Token::Dot,
				Token::Identifier("test".to_string()),
				Token::Semicolon,
				Token::Int,
				Token::Identifier("main".to_string()),
				Token::OpenParen,
				Token::CloseParen,
				Token::OpenBrace,
				Token::Int,
				Token::Identifier("a".to_string()),
				Token::Eq,
				Token::IntegerLiteral("5".to_string()),
				Token::Semicolon,
				Token::CloseBrace
			]
	);
}

#[test]
fn test_with_structure_pattern() {
	let lexer = Lexer::new();
	let ret = lexer.scan("\"string-riteral\" /* comment test */");
	assert!(
		ret.unwrap()
			== vec![Token::StringLiteral("\"string-riteral\"".to_string())]
	);
}
