#[derive(Debug, PartialEq, Eq)]
pub enum Token {
	// 記号
	OpenParen,    // (
	CloseParen,   // )
	OpenBrace,    // {
	CloseBrace,   // }
	OpenBracket,  // [
	CloseBracket, // ]
	Dot,          // .
	Semicolon,    // ;
	Eq,           // =
	EqEq,         // ==
	Lt,           // <
	Le,           // <=
	Gt,           // >
	Ge,           // >=

	// 四則演算
	Plus,
	Minus,
	Star,  // *
	Slash, // /

	// 予約語
	Void,
	Char,
	Short,
	Int,
	Long,
	Struct,
	Union,
	Enum,
	Static,
	Extern,
	Const,
	Signed,
	Unsigned,
	If,
	Else,
	Switch,
	Case,
	Default,
	While,
	Do,
	For,
	Return,
	Break,
	Continue,
	Goto,
	Typedef,
	Import,
	Sizeof,

	// 識別子など
	StringLiteral(String),
	Identifier(String),
	IntegerLiteral(String),
}
