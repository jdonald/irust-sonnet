#![allow(dead_code)]

use crate::lexer::Token;
use crate::interpreter::Value;

#[derive(Debug, Clone)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    NotEq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    And,
    Or,
}

#[derive(Debug, Clone)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, Clone)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: Expr,
}

#[derive(Debug, Clone)]
pub enum Pattern {
    Literal(Value),
    Identifier(String),
    Wildcard,
    RangeInclusive(i64, i64),
    RangeExclusive(i64, i64),
    Or(Vec<Pattern>),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Integer(i64),
    Float(f64),
    Bool(bool),
    StringLit(String),
    Identifier(String),
    BinaryOp {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    UnaryOp {
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Assign {
        name: String,
        value: Box<Expr>,
    },
    IndexAssign {
        object: Box<Expr>,
        index: Box<Expr>,
        value: Box<Expr>,
    },
    FieldAssign {
        object: Box<Expr>,
        field: String,
        value: Box<Expr>,
    },
    CompoundAssign {
        name: String,
        op: BinOp,
        value: Box<Expr>,
    },
    Call {
        name: String,
        args: Vec<Expr>,
    },
    MethodCall {
        object: Box<Expr>,
        method: String,
        args: Vec<Expr>,
    },
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    FieldAccess {
        object: Box<Expr>,
        field: String,
    },
    Array(Vec<Expr>),
    VecMacro(Vec<Expr>),
    Range {
        start: Box<Expr>,
        end: Box<Expr>,
        inclusive: bool,
    },
    Block(Vec<Stmt>),
    If {
        condition: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Option<Box<Expr>>,
    },
    Match {
        subject: Box<Expr>,
        arms: Vec<MatchArm>,
    },
    Println(Vec<Expr>),
    Format(Vec<Expr>),
    StructInit {
        name: String,
        fields: Vec<(String, Expr)>,
    },
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let {
        name: String,
        mutable: bool,
        value: Option<Expr>,
    },
    ExprStmt(Expr),
    Return(Option<Expr>),
    FnDef {
        name: String,
        params: Vec<(String, String)>,
        body: Vec<Stmt>,
        return_type: Option<String>,
    },
    StructDef {
        name: String,
        fields: Vec<(String, String)>,
    },
    While {
        condition: Expr,
        body: Vec<Stmt>,
    },
    For {
        var: String,
        iter: Expr,
        body: Vec<Stmt>,
    },
    Break,
    Continue,
}

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    fn current(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::EOF)
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos + 1).unwrap_or(&Token::EOF)
    }

    fn peek_at(&self, offset: usize) -> &Token {
        self.tokens.get(self.pos + offset).unwrap_or(&Token::EOF)
    }

    fn advance(&mut self) -> &Token {
        let t = self.tokens.get(self.pos).unwrap_or(&Token::EOF);
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
        t
    }

    fn expect(&mut self, expected: &Token) -> Result<(), String> {
        if self.current() == expected {
            self.advance();
            Ok(())
        } else {
            Err(format!(
                "Expected {:?}, got {:?}",
                expected,
                self.current()
            ))
        }
    }

    fn expect_ident(&mut self) -> Result<String, String> {
        match self.current().clone() {
            Token::Ident(s) => {
                self.advance();
                Ok(s)
            }
            t => Err(format!("Expected identifier, got {:?}", t)),
        }
    }

    pub fn parse_program(&mut self) -> Result<Vec<Stmt>, String> {
        let mut stmts = Vec::new();
        while self.current() != &Token::EOF {
            let stmt = self.parse_stmt()?;
            stmts.push(stmt);
        }
        Ok(stmts)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, String> {
        match self.current().clone() {
            Token::Let => self.parse_let(),
            Token::Fn => self.parse_fn_def(),
            Token::Struct => self.parse_struct_def(),
            Token::While => self.parse_while(),
            Token::For => self.parse_for(),
            Token::Return => {
                self.advance();
                if self.current() == &Token::Semicolon || self.current() == &Token::RBrace {
                    if self.current() == &Token::Semicolon {
                        self.advance();
                    }
                    Ok(Stmt::Return(None))
                } else {
                    let e = self.parse_expr()?;
                    if self.current() == &Token::Semicolon {
                        self.advance();
                    }
                    Ok(Stmt::Return(Some(e)))
                }
            }
            Token::Break => {
                self.advance();
                if self.current() == &Token::Semicolon {
                    self.advance();
                }
                Ok(Stmt::Break)
            }
            Token::Continue => {
                self.advance();
                if self.current() == &Token::Semicolon {
                    self.advance();
                }
                Ok(Stmt::Continue)
            }
            _ => {
                let e = self.parse_expr()?;
                if self.current() == &Token::Semicolon {
                    self.advance();
                    Ok(Stmt::ExprStmt(e))
                } else {
                    Ok(Stmt::ExprStmt(e))
                }
            }
        }
    }

    fn parse_let(&mut self) -> Result<Stmt, String> {
        self.advance(); // consume 'let'
        let mutable = if self.current() == &Token::Mut {
            self.advance();
            true
        } else {
            false
        };
        let name = self.expect_ident()?;
        // optional type annotation
        if self.current() == &Token::Colon {
            self.advance();
            // consume type
            self.parse_type_annotation()?;
        }
        if self.current() == &Token::Eq {
            self.advance();
            let value = self.parse_expr()?;
            if self.current() == &Token::Semicolon {
                self.advance();
            }
            Ok(Stmt::Let {
                name,
                mutable,
                value: Some(value),
            })
        } else {
            if self.current() == &Token::Semicolon {
                self.advance();
            }
            Ok(Stmt::Let {
                name,
                mutable,
                value: None,
            })
        }
    }

    fn parse_type_annotation(&mut self) -> Result<String, String> {
        // Parse a type like i64, String, Vec<i64>, etc.
        let mut ty = String::new();
        match self.current().clone() {
            Token::Ident(s) => {
                ty.push_str(&s);
                self.advance();
                if self.current() == &Token::Lt {
                    self.advance();
                    let inner = self.parse_type_annotation()?;
                    ty.push('<');
                    ty.push_str(&inner);
                    ty.push('>');
                    self.expect(&Token::Gt)?;
                }
            }
            _ => return Err(format!("Expected type, got {:?}", self.current())),
        }
        Ok(ty)
    }

    fn parse_fn_def(&mut self) -> Result<Stmt, String> {
        self.advance(); // consume 'fn'
        let name = self.expect_ident()?;
        self.expect(&Token::LParen)?;
        let mut params = Vec::new();
        while self.current() != &Token::RParen && self.current() != &Token::EOF {
            // optional mut
            if self.current() == &Token::Mut {
                self.advance();
            }
            let pname = self.expect_ident()?;
            let ptype = if self.current() == &Token::Colon {
                self.advance();
                self.parse_type_annotation()?
            } else {
                String::new()
            };
            params.push((pname, ptype));
            if self.current() == &Token::Comma {
                self.advance();
            }
        }
        self.expect(&Token::RParen)?;
        let return_type = if self.current() == &Token::Arrow {
            self.advance();
            Some(self.parse_type_annotation()?)
        } else {
            None
        };
        self.expect(&Token::LBrace)?;
        let body = self.parse_block_stmts()?;
        self.expect(&Token::RBrace)?;
        Ok(Stmt::FnDef {
            name,
            params,
            body,
            return_type,
        })
    }

    fn parse_struct_def(&mut self) -> Result<Stmt, String> {
        self.advance(); // consume 'struct'
        let name = self.expect_ident()?;
        self.expect(&Token::LBrace)?;
        let mut fields = Vec::new();
        while self.current() != &Token::RBrace && self.current() != &Token::EOF {
            let fname = self.expect_ident()?;
            self.expect(&Token::Colon)?;
            let ftype = self.parse_type_annotation()?;
            fields.push((fname, ftype));
            if self.current() == &Token::Comma {
                self.advance();
            }
        }
        self.expect(&Token::RBrace)?;
        Ok(Stmt::StructDef { name, fields })
    }

    fn parse_while(&mut self) -> Result<Stmt, String> {
        self.advance(); // consume 'while'
        let condition = self.parse_expr()?;
        self.expect(&Token::LBrace)?;
        let body = self.parse_block_stmts()?;
        self.expect(&Token::RBrace)?;
        Ok(Stmt::While { condition, body })
    }

    fn parse_for(&mut self) -> Result<Stmt, String> {
        self.advance(); // consume 'for'
        let var = self.expect_ident()?;
        self.expect(&Token::In)?;
        let iter = self.parse_expr()?;
        self.expect(&Token::LBrace)?;
        let body = self.parse_block_stmts()?;
        self.expect(&Token::RBrace)?;
        Ok(Stmt::For { var, iter, body })
    }

    fn parse_block_stmts(&mut self) -> Result<Vec<Stmt>, String> {
        let mut stmts = Vec::new();
        while self.current() != &Token::RBrace && self.current() != &Token::EOF {
            let stmt = self.parse_stmt()?;
            stmts.push(stmt);
        }
        Ok(stmts)
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        self.parse_assign()
    }

    fn parse_assign(&mut self) -> Result<Expr, String> {
        // Check if it's an assignment: ident = expr or ident op= expr
        // But we need to distinguish from ==
        // We'll parse the left side first as a regular expression up to binary level
        // then check for = or op=

        // Look ahead to see if this is an assignment
        let is_simple_assign = matches!(self.current(), Token::Ident(_))
            && matches!(self.peek(), Token::Eq | Token::PlusEq | Token::MinusEq | Token::StarEq | Token::SlashEq);

        if is_simple_assign {
            let name = match self.advance().clone() {
                Token::Ident(s) => s,
                _ => unreachable!(),
            };
            let tok = self.advance().clone();
            match tok {
                Token::Eq => {
                    let value = self.parse_expr()?;
                    return Ok(Expr::Assign {
                        name,
                        value: Box::new(value),
                    });
                }
                Token::PlusEq => {
                    let value = self.parse_expr()?;
                    return Ok(Expr::CompoundAssign {
                        name,
                        op: BinOp::Add,
                        value: Box::new(value),
                    });
                }
                Token::MinusEq => {
                    let value = self.parse_expr()?;
                    return Ok(Expr::CompoundAssign {
                        name,
                        op: BinOp::Sub,
                        value: Box::new(value),
                    });
                }
                Token::StarEq => {
                    let value = self.parse_expr()?;
                    return Ok(Expr::CompoundAssign {
                        name,
                        op: BinOp::Mul,
                        value: Box::new(value),
                    });
                }
                Token::SlashEq => {
                    let value = self.parse_expr()?;
                    return Ok(Expr::CompoundAssign {
                        name,
                        op: BinOp::Div,
                        value: Box::new(value),
                    });
                }
                _ => unreachable!(),
            }
        }

        let mut expr = self.parse_or()?;

        // Check for postfix assignment on indexed or field access
        if self.current() == &Token::Eq {
            // expr = value
            self.advance();
            let value = self.parse_expr()?;
            expr = self.make_assign_expr(expr, value)?;
        } else if self.current() == &Token::PlusEq {
            self.advance();
            let value = self.parse_expr()?;
            expr = self.make_compound_assign_expr(expr, BinOp::Add, value)?;
        } else if self.current() == &Token::MinusEq {
            self.advance();
            let value = self.parse_expr()?;
            expr = self.make_compound_assign_expr(expr, BinOp::Sub, value)?;
        }

        Ok(expr)
    }

    fn make_assign_expr(&self, target: Expr, value: Expr) -> Result<Expr, String> {
        match target {
            Expr::Index { object, index } => Ok(Expr::IndexAssign {
                object,
                index,
                value: Box::new(value),
            }),
            Expr::FieldAccess { object, field } => Ok(Expr::FieldAssign {
                object,
                field,
                value: Box::new(value),
            }),
            Expr::Identifier(name) => Ok(Expr::Assign {
                name,
                value: Box::new(value),
            }),
            _ => Err(format!("Invalid assignment target")),
        }
    }

    fn make_compound_assign_expr(&self, target: Expr, op: BinOp, value: Expr) -> Result<Expr, String> {
        match target {
            Expr::Identifier(name) => Ok(Expr::CompoundAssign {
                name,
                op,
                value: Box::new(value),
            }),
            _ => Err(format!("Invalid compound assignment target")),
        }
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and()?;
        while self.current() == &Token::Or {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::BinaryOp {
                op: BinOp::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_equality()?;
        while self.current() == &Token::And {
            self.advance();
            let right = self.parse_equality()?;
            left = Expr::BinaryOp {
                op: BinOp::And,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_comparison()?;
        loop {
            let op = match self.current() {
                Token::EqEq => BinOp::Eq,
                Token::NotEq => BinOp::NotEq,
                _ => break,
            };
            self.advance();
            let right = self.parse_comparison()?;
            left = Expr::BinaryOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_additive()?;
        loop {
            let op = match self.current() {
                Token::Lt => BinOp::Lt,
                Token::Gt => BinOp::Gt,
                Token::LtEq => BinOp::LtEq,
                Token::GtEq => BinOp::GtEq,
                _ => break,
            };
            self.advance();
            let right = self.parse_additive()?;
            left = Expr::BinaryOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let op = match self.current() {
                Token::Plus => BinOp::Add,
                Token::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_multiplicative()?;
            left = Expr::BinaryOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.current() {
                Token::Star => BinOp::Mul,
                Token::Slash => BinOp::Div,
                Token::Percent => BinOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            left = Expr::BinaryOp {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.current().clone() {
            Token::Minus => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expr::UnaryOp {
                    op: UnaryOp::Neg,
                    operand: Box::new(operand),
                })
            }
            Token::Not => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expr::UnaryOp {
                    op: UnaryOp::Not,
                    operand: Box::new(operand),
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.current().clone() {
                Token::Dot => {
                    self.advance();
                    match self.current().clone() {
                        Token::Ident(method) => {
                            self.advance();
                            if self.current() == &Token::LParen {
                                self.advance();
                                let args = self.parse_args()?;
                                self.expect(&Token::RParen)?;
                                expr = Expr::MethodCall {
                                    object: Box::new(expr),
                                    method,
                                    args,
                                };
                            } else {
                                expr = Expr::FieldAccess {
                                    object: Box::new(expr),
                                    field: method,
                                };
                            }
                        }
                        _ => return Err(format!("Expected field or method name after '.'")),
                    }
                }
                Token::LBracket => {
                    self.advance();
                    let index = self.parse_expr()?;
                    self.expect(&Token::RBracket)?;
                    expr = Expr::Index {
                        object: Box::new(expr),
                        index: Box::new(index),
                    };
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_args(&mut self) -> Result<Vec<Expr>, String> {
        let mut args = Vec::new();
        while self.current() != &Token::RParen && self.current() != &Token::EOF {
            args.push(self.parse_expr()?);
            if self.current() == &Token::Comma {
                self.advance();
            }
        }
        Ok(args)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.current().clone() {
            Token::Integer(n) => {
                self.advance();
                // check for range
                if self.current() == &Token::DotDot {
                    self.advance();
                    let end = self.parse_primary()?;
                    return Ok(Expr::Range {
                        start: Box::new(Expr::Integer(n)),
                        end: Box::new(end),
                        inclusive: false,
                    });
                } else if self.current() == &Token::DotDotEq {
                    self.advance();
                    let end = self.parse_primary()?;
                    return Ok(Expr::Range {
                        start: Box::new(Expr::Integer(n)),
                        end: Box::new(end),
                        inclusive: true,
                    });
                }
                Ok(Expr::Integer(n))
            }
            Token::Float(f) => {
                self.advance();
                Ok(Expr::Float(f))
            }
            Token::True => {
                self.advance();
                Ok(Expr::Bool(true))
            }
            Token::False => {
                self.advance();
                Ok(Expr::Bool(false))
            }
            Token::StringLit(s) => {
                self.advance();
                Ok(Expr::StringLit(s))
            }
            Token::Ident(name) => {
                self.advance();
                // Check for struct init: Name { field: expr, ... }
                // Only if next is LBrace and the name starts with uppercase (or we can be more liberal)
                if self.current() == &Token::LBrace && name.chars().next().map_or(false, |c| c.is_uppercase()) {
                    // struct init
                    self.advance();
                    let mut fields = Vec::new();
                    while self.current() != &Token::RBrace && self.current() != &Token::EOF {
                        let fname = self.expect_ident()?;
                        self.expect(&Token::Colon)?;
                        let fval = self.parse_expr()?;
                        fields.push((fname, fval));
                        if self.current() == &Token::Comma {
                            self.advance();
                        }
                    }
                    self.expect(&Token::RBrace)?;
                    return Ok(Expr::StructInit { name, fields });
                }
                // function call
                if self.current() == &Token::LParen {
                    self.advance();
                    let args = self.parse_args()?;
                    self.expect(&Token::RParen)?;
                    return Ok(Expr::Call { name, args });
                }
                // range with identifier start
                if self.current() == &Token::DotDot {
                    self.advance();
                    let end = self.parse_primary()?;
                    return Ok(Expr::Range {
                        start: Box::new(Expr::Identifier(name)),
                        end: Box::new(end),
                        inclusive: false,
                    });
                } else if self.current() == &Token::DotDotEq {
                    self.advance();
                    let end = self.parse_primary()?;
                    return Ok(Expr::Range {
                        start: Box::new(Expr::Identifier(name)),
                        end: Box::new(end),
                        inclusive: true,
                    });
                }
                Ok(Expr::Identifier(name))
            }
            Token::LParen => {
                self.advance();
                let e = self.parse_expr()?;
                self.expect(&Token::RParen)?;
                Ok(e)
            }
            Token::LBracket => {
                self.advance();
                let mut elements = Vec::new();
                while self.current() != &Token::RBracket && self.current() != &Token::EOF {
                    elements.push(self.parse_expr()?);
                    if self.current() == &Token::Comma {
                        self.advance();
                    }
                }
                self.expect(&Token::RBracket)?;
                Ok(Expr::Array(elements))
            }
            Token::LBrace => {
                self.advance();
                let stmts = self.parse_block_stmts()?;
                self.expect(&Token::RBrace)?;
                Ok(Expr::Block(stmts))
            }
            Token::If => self.parse_if(),
            Token::Match => self.parse_match(),
            Token::PrintlnMacro => self.parse_println(),
            Token::FormatMacro => self.parse_format_macro(),
            Token::VecMacro => {
                self.advance();
                self.expect(&Token::LBracket)?;
                let mut elements = Vec::new();
                while self.current() != &Token::RBracket && self.current() != &Token::EOF {
                    elements.push(self.parse_expr()?);
                    if self.current() == &Token::Comma {
                        self.advance();
                    }
                }
                self.expect(&Token::RBracket)?;
                Ok(Expr::VecMacro(elements))
            }
            t => Err(format!("Unexpected token in expression: {:?}", t)),
        }
    }

    fn parse_if(&mut self) -> Result<Expr, String> {
        self.advance(); // consume 'if'
        let condition = self.parse_or()?;
        self.expect(&Token::LBrace)?;
        let then_stmts = self.parse_block_stmts()?;
        self.expect(&Token::RBrace)?;
        let else_branch = if self.current() == &Token::Else {
            self.advance();
            if self.current() == &Token::If {
                Some(Box::new(self.parse_if()?))
            } else {
                self.expect(&Token::LBrace)?;
                let else_stmts = self.parse_block_stmts()?;
                self.expect(&Token::RBrace)?;
                Some(Box::new(Expr::Block(else_stmts)))
            }
        } else {
            None
        };
        Ok(Expr::If {
            condition: Box::new(condition),
            then_branch: Box::new(Expr::Block(then_stmts)),
            else_branch,
        })
    }

    fn parse_match(&mut self) -> Result<Expr, String> {
        self.advance(); // consume 'match'
        let subject = self.parse_or()?;
        self.expect(&Token::LBrace)?;
        let mut arms = Vec::new();
        while self.current() != &Token::RBrace && self.current() != &Token::EOF {
            let pattern = self.parse_pattern()?;
            self.expect(&Token::FatArrow)?;
            let body = if self.current() == &Token::LBrace {
                self.advance();
                let stmts = self.parse_block_stmts()?;
                self.expect(&Token::RBrace)?;
                Expr::Block(stmts)
            } else {
                self.parse_expr()?
            };
            if self.current() == &Token::Comma {
                self.advance();
            }
            arms.push(MatchArm { pattern, body });
        }
        self.expect(&Token::RBrace)?;
        Ok(Expr::Match {
            subject: Box::new(subject),
            arms,
        })
    }

    fn parse_pattern(&mut self) -> Result<Pattern, String> {
        let mut patterns = vec![self.parse_single_pattern()?];
        // handle | for or-patterns
        // Note: Token::Or is || not |, but we'll handle this case
        // We need single | for patterns - let's check if we see | by looking at raw chars
        // Actually in our lexer we don't have single |, so we'll use comma-separated in some cases
        // For now, just return single pattern
        if patterns.len() == 1 {
            Ok(patterns.remove(0))
        } else {
            Ok(Pattern::Or(patterns))
        }
    }

    fn parse_single_pattern(&mut self) -> Result<Pattern, String> {
        match self.current().clone() {
            Token::Ident(s) if s == "_" => {
                self.advance();
                Ok(Pattern::Wildcard)
            }
            Token::Ident(s) => {
                self.advance();
                Ok(Pattern::Identifier(s))
            }
            Token::Integer(n) => {
                self.advance();
                // check for range pattern
                if self.current() == &Token::DotDotEq {
                    self.advance();
                    match self.current().clone() {
                        Token::Integer(m) => {
                            self.advance();
                            Ok(Pattern::RangeInclusive(n, m))
                        }
                        t => Err(format!("Expected integer in range pattern, got {:?}", t)),
                    }
                } else if self.current() == &Token::DotDot {
                    self.advance();
                    match self.current().clone() {
                        Token::Integer(m) => {
                            self.advance();
                            Ok(Pattern::RangeExclusive(n, m))
                        }
                        t => Err(format!("Expected integer in range pattern, got {:?}", t)),
                    }
                } else {
                    Ok(Pattern::Literal(Value::Int(n)))
                }
            }
            Token::Minus => {
                self.advance();
                match self.current().clone() {
                    Token::Integer(n) => {
                        self.advance();
                        Ok(Pattern::Literal(Value::Int(-n)))
                    }
                    t => Err(format!("Expected integer after - in pattern, got {:?}", t)),
                }
            }
            Token::StringLit(s) => {
                self.advance();
                Ok(Pattern::Literal(Value::Str(s)))
            }
            Token::True => {
                self.advance();
                Ok(Pattern::Literal(Value::Bool(true)))
            }
            Token::False => {
                self.advance();
                Ok(Pattern::Literal(Value::Bool(false)))
            }
            t => Err(format!("Invalid pattern: {:?}", t)),
        }
    }

    fn parse_println(&mut self) -> Result<Expr, String> {
        self.advance(); // consume PrintlnMacro token
        self.expect(&Token::LParen)?;
        let mut args = Vec::new();
        while self.current() != &Token::RParen && self.current() != &Token::EOF {
            args.push(self.parse_expr()?);
            if self.current() == &Token::Comma {
                self.advance();
            }
        }
        self.expect(&Token::RParen)?;
        Ok(Expr::Println(args))
    }

    fn parse_format_macro(&mut self) -> Result<Expr, String> {
        self.advance(); // consume FormatMacro token
        self.expect(&Token::LParen)?;
        let mut args = Vec::new();
        while self.current() != &Token::RParen && self.current() != &Token::EOF {
            args.push(self.parse_expr()?);
            if self.current() == &Token::Comma {
                self.advance();
            }
        }
        self.expect(&Token::RParen)?;
        Ok(Expr::Format(args))
    }
}
