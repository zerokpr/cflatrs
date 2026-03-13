use std::{result, vec::Vec};

pub struct Parser {
    pub tokens: Vec<&'static str>,
}

impl Parser {
    pub fn new(tokens: Vec<&'static str>) -> Self {
        Self { tokens }
    }

    pub fn compilation_unit(&self) -> Result<CompilationUnit, String> {
        let mut idx = 0;
        let (import_stmts, idx) = self.import_stmts(idx)?;
        let ret = CompilationUnit { import_stmts };

        Ok(ret)
    }

    fn import_stmts(&self, pos: usize) -> Result<(ImportStmts, usize), String> {
        let mut stmts = Vec::new();
        let mut pos = pos;
        loop {
            match self.import_stmt(pos) {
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
                    return Err(message);
                }
            }
        }
    }

    fn import_stmt(&self, pos: usize) -> Result<Option<(ImportStmt, usize)>, String> {
        let mut ret = Vec::new();

        if pos + 3 < self.tokens.len() {
            return Ok(None);
        }
        if self.tokens[pos] != "import" {
            return Ok(None);
        }

        Ok(Some((ImportStmt { module_name: ret }, pos)))
    }
}

pub struct CompilationUnit {
    pub import_stmts: ImportStmts,
}

#[derive(Debug)]
pub struct ImportStmts {
    pub import_stmt_list: Vec<ImportStmt>,
}

#[derive(Debug)]
pub struct ImportStmt {
    pub module_name: Vec<&'static str>, // 要素は1以上
}
