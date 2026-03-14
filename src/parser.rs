use std::vec::Vec;

pub struct Parser<'lexer> {
	pub tokens: Vec<&'lexer str>,
}

impl<'a> Parser<'a> {
	pub fn new(tokens: Vec<&'static str>) -> Self {
		Self { tokens }
	}

	pub fn parse_compilation_unit(&self) -> Result<CompilationUnit, String> {
		let mut idx = 0;
		let (import_stmts, idx) = self.parse_import_stmts(idx)?;
		let ret = CompilationUnit { import_stmts };

		Ok(ret)
	}

	/// importが並んでいる箇所を読み込む
	fn parse_import_stmts(
		&self,
		pos: usize,
	) -> Result<(ImportStmts, usize), String> {
		let mut stmts = Vec::new();
		let mut pos = pos;
		loop {
			match self.parse_import_stmt(pos) {
				Ok(Some((import_stmt, next_pos))) => {
					stmts.push(import_stmt);
					pos = next_pos;
				}
				Ok(None) => {
					return Ok((
						ImportStmts {
							import_stmt_list: stmts,
						},
						pos,
					));
				}
				Err(message) => {
					return Err(message.to_string());
				}
			}
		}
	}

	/// import文単体を読み込む
	/// import文がなければOk(None)
	fn parse_import_stmt(
		&self,
		mut pos: usize,
	) -> Result<Option<(ImportStmt, usize)>, &str> {
		let mut ret = "".to_string();

		if pos + 3 < self.tokens.len() {
			return Ok(None);
		}

		if self.tokens[pos] != "import" {
			return Ok(None);
		} else {
			pos += 1;

			if pos + 1 >= self.tokens.len() {
				return Err(
					"[Parser] parser has reached EOF in import statement",
				);
			}
		}

		Ok(Some((ImportStmt { module_name: ret }, pos)))
	}
}

#[derive(Debug, Eq, PartialEq)]
pub struct CompilationUnit {
	pub import_stmts: ImportStmts,
}

#[derive(Debug, Eq, PartialEq)]
pub struct ImportStmts {
	pub import_stmt_list: Vec<ImportStmt>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct ImportStmt {
	pub module_name: String, // 要素は1以上
}

// pub mod test {

// 	use crate::lexer::Lexer;
// 	use crate::parser::*;

// 	#[test]
// 	fn parse_import_stmt_test() {
// 		let lexer = Lexer::new();
// 		let ret = lexer.scan("import test.mod; import test_mod;").unwrap();
// 		let parser = Parser::new(ret);
// 		let ret = parser.parse_compilation_unit().unwrap();
// 		assert!(
// 			ret == CompilationUnit {
// 				import_stmts: ImportStmts {
// 					import_stmt_list: vec![
// 						ImportStmt {
// 							module_name: "test.mod".to_string()
// 						},
// 						ImportStmt {
// 							module_name: "test_mod".to_string()
// 						}
// 					],
// 				}
// 			}
// 		)
// 	}
// }
