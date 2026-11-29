use std::collections::HashMap;

// ============================================================================
// 1. PRNG (XorShift64) & POLİMORFİK İSİM ÜRETİCİ
// ============================================================================
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E3779B97F4A7C15 } else { seed },
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn next_u8(&mut self) -> u8 {
        (self.next_u64() & 0xFF) as u8
    }

    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 16) as u32
    }

    pub fn gen_ident(&mut self, len: usize) -> String {
        let chars = [b'l', b'I', b'1', b'O', b'0', b'_'];
        let mut s = String::with_capacity(len + 2);
        s.push('_');
        s.push(if self.next_u64() % 2 == 0 { 'l' } else { 'I' });
        for _ in 0..len {
            let idx = (self.next_u64() as usize) % chars.len();
            s.push(chars[idx] as char);
        }
        s
    }

    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        let n = slice.len();
        for i in (1..n).rev() {
            let j = (self.next_u64() as usize) % (i + 1);
            slice.swap(i, j);
        }
    }
}

// ============================================================================
// 2. LUAU LEXER (::, ->, type, continue, ... destekli)
// ============================================================================
#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Ident(String),
    Num(f64),
    Str(String),
    Local, Function, If, Then, Elseif, Else, End, While, Do, For, In,
    Return, Break, Continue, True, False, Nil, And, Or, Not, Repeat, Until,
    Plus, Minus, Star, Slash, Percent, Caret, DotDot, Hash,
    EqEq, TildeEq, Lt, Le, Gt, Ge, Eq,
    PlusEq, MinusEq, StarEq, SlashEq, DotDotEq,
    LParen, RParen, LBrace, RBrace, LBracket, RBracket,
    Comma, Semi, Dot, Colon, ColonColon, Arrow, Pipe, Amp, Question, DotDotDot,
    Eof,
}

fn lex(src: &str) -> Result<Vec<Tok>, String> {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut i = 0;
    let mut toks = Vec::new();

    while i < n {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'-' && i + 1 < n && bytes[i + 1] == b'-' {
            i += 2;
            if i + 1 < n && bytes[i] == b'[' && bytes[i + 1] == b'[' {
                i += 2;
                while i + 1 < n && !(bytes[i] == b']' && bytes[i + 1] == b']') {
                    i += 1;
                }
                i = (i + 2).min(n);
            } else {
                while i < n && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            continue;
        }
        if b == b'[' && i + 1 < n && bytes[i + 1] == b'[' {
            i += 2;
            let start = i;
            while i + 1 < n && !(bytes[i] == b']' && bytes[i + 1] == b']') {
                i += 1;
            }
            let s = String::from_utf8_lossy(&bytes[start..i]).to_string();
            i = (i + 2).min(n);
            toks.push(Tok::Str(s));
            continue;
        }
        if b == b'"' || b == b'\'' {
            let quote = b;
            i += 1;
            let mut s = String::new();
            while i < n && bytes[i] != quote {
                if bytes[i] == b'\\' && i + 1 < n {
                    i += 1;
                    match bytes[i] {
                        b'n' => s.push('\n'),
                        b't' => s.push('\t'),
                        b'r' => s.push('\r'),
                        b'\\' => s.push('\\'),
                        b'"' => s.push('"'),
                        b'\'' => s.push('\''),
                        other => s.push(other as char),
                    }
                } else {
                    let ch = src[i..].chars().next().unwrap();
                    s.push(ch);
                    i += ch.len_utf8();
                    continue;
                }
                i += 1;
            }
            if i < n {
                i += 1;
            }
            toks.push(Tok::Str(s));
            continue;
        }
        if b.is_ascii_digit() || (b == b'.' && i + 1 < n && bytes[i + 1].is_ascii_digit()) {
            let start = i;
            if b == b'0' && i + 1 < n && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
                i += 2;
                while i < n && bytes[i].is_ascii_hexdigit() {
                    i += 1;
                }
                let val = u64::from_str_radix(&src[start + 2..i], 16).unwrap_or(0) as f64;
                toks.push(Tok::Num(val));
            } else {
                while i < n && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                    i += 1;
                }
                let val = src[start..i].parse::<f64>().unwrap_or(0.0);
                toks.push(Tok::Num(val));
            }
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            while i < n && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let ident = &src[start..i];
            let tok = match ident {
                "local" => Tok::Local,
                "function" => Tok::Function,
                "if" => Tok::If,
                "then" => Tok::Then,
                "elseif" => Tok::Elseif,
                "else" => Tok::Else,
                "end" => Tok::End,
                "while" => Tok::While,
                "do" => Tok::Do,
                "for" => Tok::For,
                "in" => Tok::In,
                "return" => Tok::Return,
                "break" => Tok::Break,
                "continue" => Tok::Continue,
                "true" => Tok::True,
                "false" => Tok::False,
                "nil" => Tok::Nil,
                "and" => Tok::And,
                "or" => Tok::Or,
                "not" => Tok::Not,
                "repeat" => Tok::Repeat,
                "until" => Tok::Until,
                _ => Tok::Ident(ident.to_string()),
            };
            toks.push(tok);
            continue;
        }
        let two = if i + 1 < n { &bytes[i..i + 2] } else { b"" };
        if two == b"::" { toks.push(Tok::ColonColon); i += 2; continue; }
        if two == b"->" { toks.push(Tok::Arrow); i += 2; continue; }
        if two == b"==" { toks.push(Tok::EqEq); i += 2; continue; }
        if two == b"~=" { toks.push(Tok::TildeEq); i += 2; continue; }
        if two == b"<=" { toks.push(Tok::Le); i += 2; continue; }
        if two == b">=" { toks.push(Tok::Ge); i += 2; continue; }
        if two == b"+=" { toks.push(Tok::PlusEq); i += 2; continue; }
        if two == b"-=" { toks.push(Tok::MinusEq); i += 2; continue; }
        if two == b"*=" { toks.push(Tok::StarEq); i += 2; continue; }
        if two == b"/=" { toks.push(Tok::SlashEq); i += 2; continue; }
        if i + 2 < n && &bytes[i..i + 3] == b"..=" { toks.push(Tok::DotDotEq); i += 3; continue; }
        if i + 2 < n && &bytes[i..i + 3] == b"..." { toks.push(Tok::DotDotDot); i += 3; continue; }
        if two == b".." { toks.push(Tok::DotDot); i += 2; continue; }

        let single = match b {
            b'+' => Some(Tok::Plus),
            b'-' => Some(Tok::Minus),
            b'*' => Some(Tok::Star),
            b'/' => Some(Tok::Slash),
            b'%' => Some(Tok::Percent),
            b'^' => Some(Tok::Caret),
            b'#' => Some(Tok::Hash),
            b'<' => Some(Tok::Lt),
            b'>' => Some(Tok::Gt),
            b'=' => Some(Tok::Eq),
            b'(' => Some(Tok::LParen),
            b')' => Some(Tok::RParen),
            b'{' => Some(Tok::LBrace),
            b'}' => Some(Tok::RBrace),
            b'[' => Some(Tok::LBracket),
            b']' => Some(Tok::RBracket),
            b',' => Some(Tok::Comma),
            b';' => Some(Tok::Semi),
            b'.' => Some(Tok::Dot),
            b':' => Some(Tok::Colon),
            b'|' => Some(Tok::Pipe),
            b'&' => Some(Tok::Amp),
            b'?' => Some(Tok::Question),
            _ => None,
        };
        if let Some(t) = single {
            toks.push(t);
            i += 1;
        } else {
            return Err(format!("Beklenmeyen karakter: '{}'", b as char));
        }
    }
    toks.push(Tok::Eof);
    Ok(toks)
}

// ============================================================================
// 3. LUAU AST & PARSER (--!strict Tip Sistemi + Metot + Continue + Vararg)
// ============================================================================
#[derive(Clone, Debug)]
enum BinOp {
    Add, Sub, Mul, Div, Mod, Pow, Concat,
    Eq, Neq, Lt, Le, Gt, Ge, And, Or,
}

#[derive(Clone, Debug)]
enum UnOp {
    Neg, Not, Len,
}

#[derive(Clone, Debug)]
enum Expr {
    Nil,
    Bool(bool),
    Num(f64),
    Str(String),
    Var(String),
    Varargs,
    Bin(Box<Expr>, BinOp, Box<Expr>),
    Un(UnOp, Box<Expr>),
    Index(Box<Expr>, Box<Expr>),
    Field(Box<Expr>, String),
    Call(Box<Expr>, Vec<Expr>),
    MethodCall(Box<Expr>, String, Vec<Expr>),
    Table(Vec<(Option<Expr>, Expr)>),
    Func(Vec<String>, bool, Vec<Stmt>),
}

#[derive(Clone, Debug)]
enum LValue {
    Var(String),
    Index(Box<Expr>, Box<Expr>),
    Field(Box<Expr>, String),
}

#[derive(Clone, Debug)]
enum Stmt {
    Local(Vec<String>, Vec<Expr>),
    Assign(LValue, Expr),
    CompoundAssign(LValue, BinOp, Expr),
    ExprStmt(Expr),
    If(Vec<(Expr, Vec<Stmt>)>, Option<Vec<Stmt>>),
    While(Expr, Vec<Stmt>),
    Repeat(Vec<Stmt>, Expr),
    ForNum(String, Expr, Expr, Option<Expr>, Vec<Stmt>),
    ForIn(Vec<String>, Vec<Expr>, Vec<Stmt>),
    Return(Vec<Expr>),
    Break,
    Continue,
    LocalFunc(String, Vec<String>, bool, Vec<Stmt>),
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn new(toks: Vec<Tok>) -> Self {
        Self { toks, pos: 0 }
    }

    fn peek(&self) -> &Tok {
        self.toks.get(self.pos).unwrap_or(&Tok::Eof)
    }

    fn peek_n(&self, offset: usize) -> &Tok {
        self.toks.get(self.pos + offset).unwrap_or(&Tok::Eof)
    }

    fn next(&mut self) -> Tok {
        let t = self.peek().clone();
        if self.pos + 1 < self.toks.len() {
            self.pos += 1;
        }
        t
    }

    fn eat(&mut self, expected: &Tok) -> bool {
        if self.peek() == expected {
            self.next();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, expected: &Tok) -> Result<(), String> {
        if self.eat(expected) {
            Ok(())
        } else {
            Err(format!("Beklenen {:?}, bulunan {:?}", expected, self.peek()))
        }
    }

    // Luau Tip İfadelerini Güvenle Atlar (type T = ..., : Type, :: Type)
    fn skip_type(&mut self) -> Result<(), String> {
        self.skip_type_atom()?;
        while matches!(self.peek(), Tok::Pipe | Tok::Amp | Tok::Arrow) {
            self.next();
            self.skip_type_atom()?;
        }
        Ok(())
    }

    fn skip_type_atom(&mut self) -> Result<(), String> {
        match self.peek().clone() {
            Tok::LParen => {
                self.next();
                let mut depth = 1;
                while depth > 0 && *self.peek() != Tok::Eof {
                    match self.next() {
                        Tok::LParen => depth += 1,
                        Tok::RParen => depth -= 1,
                        _ => {}
                    }
                }
                if self.eat(&Tok::Arrow) {
                    self.skip_type()?;
                }
            }
            Tok::LBrace => {
                self.next();
                let mut depth = 1;
                while depth > 0 && *self.peek() != Tok::Eof {
                    match self.next() {
                        Tok::LBrace => depth += 1,
                        Tok::RBrace => depth -= 1,
                        _ => {}
                    }
                }
            }
            Tok::DotDotDot => {
                self.next();
                self.skip_type_atom()?;
            }
            Tok::Ident(_) | Tok::Nil | Tok::True | Tok::False | Tok::Str(_) => {
                self.next();
                if self.eat(&Tok::Dot) {
                    self.next();
                }
                if self.eat(&Tok::Lt) {
                    let mut depth = 1;
                    while depth > 0 && *self.peek() != Tok::Eof {
                        match self.next() {
                            Tok::Lt => depth += 1,
                            Tok::Gt => depth -= 1,
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
        while self.eat(&Tok::Question) {}
        Ok(())
    }

    fn parse_block(&mut self, stop_on: &[Tok]) -> Result<Vec<Stmt>, String> {
        let mut stmts = Vec::new();
        while *self.peek() != Tok::Eof && !stop_on.contains(self.peek()) {
            while self.eat(&Tok::Semi) {}
            if *self.peek() == Tok::Eof || stop_on.contains(self.peek()) {
                break;
            }
            if let Some(s) = self.parse_stmt_opt()? {
                stmts.push(s);
            }
        }
        Ok(stmts)
    }

    fn parse_params(&mut self) -> Result<(Vec<String>, bool), String> {
        self.expect(&Tok::LParen)?;
        let mut params = Vec::new();
        let mut has_vararg = false;
        if *self.peek() != Tok::RParen {
            loop {
                match self.next() {
                    Tok::Ident(name) => {
                        params.push(name);
                        if self.eat(&Tok::Colon) {
                            self.skip_type()?;
                        }
                    }
                    Tok::DotDotDot => {
                        has_vararg = true;
                        if self.eat(&Tok::Colon) {
                            self.skip_type()?;
                        }
                    }
                    other => return Err(format!("Parametre ismi bekleniyordu: {:?}", other)),
                }
                if !self.eat(&Tok::Comma) {
                    break;
                }
            }
        }
        self.expect(&Tok::RParen)?;
        if self.eat(&Tok::Colon) {
            self.skip_type()?;
        }
        Ok((params, has_vararg))
    }

    fn parse_stmt_opt(&mut self) -> Result<Option<Stmt>, String> {
        // `type Name = ...` veya `export type Name = ...`
        if let Tok::Ident(s) = self.peek().clone() {
            if s == "type" && matches!(self.peek_n(1), Tok::Ident(_)) && *self.peek_n(2) == Tok::Eq {
                self.next();
                self.next();
                self.next();
                self.skip_type()?;
                return Ok(None);
            }
            if s == "export" {
                if let Tok::Ident(s2) = self.peek_n(1) {
                    if s2 == "type" {
                        self.next();
                        self.next();
                        self.next();
                        if self.eat(&Tok::Eq) {
                            self.skip_type()?;
                        }
                        return Ok(None);
                    }
                }
            }
        }

        let stmt = match self.peek().clone() {
            Tok::Local => {
                self.next();
                if self.eat(&Tok::Function) {
                    let name = match self.next() {
                        Tok::Ident(s) => s,
                        other => return Err(format!("Fonksiyon ismi bekleniyordu: {:?}", other)),
                    };
                    let (params, has_vararg) = self.parse_params()?;
                    let body = self.parse_block(&[Tok::End])?;
                    self.expect(&Tok::End)?;
                    return Ok(Some(Stmt::LocalFunc(name, params, has_vararg, body)));
                }
                let mut names = Vec::new();
                loop {
                    match self.next() {
                        Tok::Ident(s) => {
                            names.push(s);
                            if self.eat(&Tok::Colon) {
                                self.skip_type()?;
                            }
                        }
                        other => return Err(format!("Değişken ismi bekleniyordu: {:?}", other)),
                    }
                    if !self.eat(&Tok::Comma) {
                        break;
                    }
                }
                let mut exprs = Vec::new();
                if self.eat(&Tok::Eq) {
                    loop {
                        exprs.push(self.parse_expr()?);
                        if !self.eat(&Tok::Comma) {
                            break;
                        }
                    }
                }
                Stmt::Local(names, exprs)
            }
            Tok::Function => {
                self.next();
                let first = match self.next() {
                    Tok::Ident(s) => s,
                    other => return Err(format!("Fonksiyon ismi bekleniyordu: {:?}", other)),
                };
                let mut target = Expr::Var(first);
                let mut is_method = false;
                loop {
                    if self.eat(&Tok::Dot) {
                        let part = match self.next() {
                            Tok::Ident(p) => p,
                            other => return Err(format!("Alan ismi bekleniyordu: {:?}", other)),
                        };
                        target = Expr::Field(Box::new(target), part);
                    } else if self.eat(&Tok::Colon) {
                        let method = match self.next() {
                            Tok::Ident(p) => p,
                            other => return Err(format!("Metot ismi bekleniyordu: {:?}", other)),
                        };
                        target = Expr::Field(Box::new(target), method);
                        is_method = true;
                        break;
                    } else {
                        break;
                    }
                }
                let (mut params, has_vararg) = self.parse_params()?;
                if is_method {
                    params.insert(0, "self".to_string());
                }
                let body = self.parse_block(&[Tok::End])?;
                self.expect(&Tok::End)?;
                let lv = Self::expr_to_lvalue(target)?;
                Stmt::Assign(lv, Expr::Func(params, has_vararg, body))
            }
            Tok::If => {
                self.next();
                let mut branches = Vec::new();
                let cond = self.parse_expr()?;
                self.expect(&Tok::Then)?;
                let body = self.parse_block(&[Tok::Elseif, Tok::Else, Tok::End])?;
                branches.push((cond, body));
                while self.eat(&Tok::Elseif) {
                    let c = self.parse_expr()?;
                    self.expect(&Tok::Then)?;
                    let b = self.parse_block(&[Tok::Elseif, Tok::Else, Tok::End])?;
                    branches.push((c, b));
                }
                let else_body = if self.eat(&Tok::Else) {
                    Some(self.parse_block(&[Tok::End])?)
                } else {
                    None
                };
                self.expect(&Tok::End)?;
                Stmt::If(branches, else_body)
            }
            Tok::While => {
                self.next();
                let cond = self.parse_expr()?;
                self.expect(&Tok::Do)?;
                let body = self.parse_block(&[Tok::End])?;
                self.expect(&Tok::End)?;
                Stmt::While(cond, body)
            }
            Tok::Repeat => {
                self.next();
                let body = self.parse_block(&[Tok::Until])?;
                self.expect(&Tok::Until)?;
                let cond = self.parse_expr()?;
                Stmt::Repeat(body, cond)
            }
            Tok::For => {
                self.next();
                let first_var = match self.next() {
                    Tok::Ident(s) => s,
                    other => return Err(format!("For döngü değişkeni bekleniyordu: {:?}", other)),
                };
                if self.eat(&Tok::Colon) { self.skip_type()?; }
                if self.eat(&Tok::Eq) {
                    let start = self.parse_expr()?;
                    self.expect(&Tok::Comma)?;
                    let end = self.parse_expr()?;
                    let step = if self.eat(&Tok::Comma) {
                        Some(self.parse_expr()?)
                    } else {
                        None
                    };
                    self.expect(&Tok::Do)?;
                    let body = self.parse_block(&[Tok::End])?;
                    self.expect(&Tok::End)?;
                    Stmt::ForNum(first_var, start, end, step, body)
                } else {
                    let mut vars = vec![first_var];
                    while self.eat(&Tok::Comma) {
                        match self.next() {
                            Tok::Ident(s) => {
                                vars.push(s);
                                if self.eat(&Tok::Colon) { self.skip_type()?; }
                            }
                            other => return Err(format!("For-in değişkeni bekleniyordu: {:?}", other)),
                        }
                    }
                    self.expect(&Tok::In)?;
                    let mut iters = Vec::new();
                    loop {
                        iters.push(self.parse_expr()?);
                        if !self.eat(&Tok::Comma) {
                            break;
                        }
                    }
                    self.expect(&Tok::Do)?;
                    let body = self.parse_block(&[Tok::End])?;
                    self.expect(&Tok::End)?;
                    Stmt::ForIn(vars, iters, body)
                }
            }
            Tok::Return => {
                self.next();
                let mut exprs = Vec::new();
                if !matches!(self.peek(), Tok::End | Tok::Else | Tok::Elseif | Tok::Until | Tok::Semi | Tok::Eof) {
                    loop {
                        exprs.push(self.parse_expr()?);
                        if !self.eat(&Tok::Comma) {
                            break;
                        }
                    }
                }
                Stmt::Return(exprs)
            }
            Tok::Break => { self.next(); Stmt::Break }
            Tok::Continue => { self.next(); Stmt::Continue }
            _ => {
                let expr = self.parse_suffixed()?;
                match self.peek().clone() {
                    Tok::Eq => {
                        self.next();
                        let rhs = self.parse_expr()?;
                        let lv = Self::expr_to_lvalue(expr)?;
                        Stmt::Assign(lv, rhs)
                    }
                    Tok::PlusEq | Tok::MinusEq | Tok::StarEq | Tok::SlashEq | Tok::DotDotEq => {
                        let op_tok = self.next();
                        let rhs = self.parse_expr()?;
                        let lv = Self::expr_to_lvalue(expr)?;
                        let op = match op_tok {
                            Tok::PlusEq => BinOp::Add,
                            Tok::MinusEq => BinOp::Sub,
                            Tok::StarEq => BinOp::Mul,
                            Tok::SlashEq => BinOp::Div,
                            _ => BinOp::Concat,
                        };
                        Stmt::CompoundAssign(lv, op, rhs)
                    }
                    _ => Stmt::ExprStmt(expr),
                }
            }
        };
        Ok(Some(stmt))
    }

    fn expr_to_lvalue(e: Expr) -> Result<LValue, String> {
        match e {
            Expr::Var(s) => Ok(LValue::Var(s)),
            Expr::Index(t, k) => Ok(LValue::Index(t, k)),
            Expr::Field(t, f) => Ok(LValue::Field(t, f)),
            _ => Err("Geçersiz atama hedefi".to_string()),
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, String> { self.parse_or() }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_and()?;
        while self.eat(&Tok::Or) {
            let rhs = self.parse_and()?;
            lhs = Expr::Bin(Box::new(lhs), BinOp::Or, Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_cmp()?;
        while self.eat(&Tok::And) {
            let rhs = self.parse_cmp()?;
            lhs = Expr::Bin(Box::new(lhs), BinOp::And, Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_cmp(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_concat()?;
        loop {
            let op = match self.peek() {
                Tok::EqEq => BinOp::Eq,
                Tok::TildeEq => BinOp::Neq,
                Tok::Lt => BinOp::Lt,
                Tok::Le => BinOp::Le,
                Tok::Gt => BinOp::Gt,
                Tok::Ge => BinOp::Ge,
                _ => break,
            };
            self.next();
            let rhs = self.parse_concat()?;
            lhs = Expr::Bin(Box::new(lhs), op, Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_concat(&mut self) -> Result<Expr, String> {
        let lhs = self.parse_add()?;
        if self.eat(&Tok::DotDot) {
            let rhs = self.parse_concat()?;
            Ok(Expr::Bin(Box::new(lhs), BinOp::Concat, Box::new(rhs)))
        } else {
            Ok(lhs)
        }
    }

    fn parse_add(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                _ => break,
            };
            self.next();
            let rhs = self.parse_mul()?;
            lhs = Expr::Bin(Box::new(lhs), op, Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                Tok::Percent => BinOp::Mod,
                _ => break,
            };
            self.next();
            let rhs = self.parse_unary()?;
            lhs = Expr::Bin(Box::new(lhs), op, Box::new(rhs));
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Tok::Minus => { self.next(); Ok(Expr::Un(UnOp::Neg, Box::new(self.parse_unary()?))) }
            Tok::Not => { self.next(); Ok(Expr::Un(UnOp::Not, Box::new(self.parse_unary()?))) }
            Tok::Hash => { self.next(); Ok(Expr::Un(UnOp::Len, Box::new(self.parse_unary()?))) }
            _ => self.parse_pow(),
        }
    }

    fn parse_pow(&mut self) -> Result<Expr, String> {
        let lhs = self.parse_suffixed()?;
        if self.eat(&Tok::Caret) {
            let rhs = self.parse_unary()?;
            Ok(Expr::Bin(Box::new(lhs), BinOp::Pow, Box::new(rhs)))
        } else {
            Ok(lhs)
        }
    }

    fn parse_args(&mut self) -> Result<Vec<Expr>, String> {
        if self.eat(&Tok::LParen) {
            let mut args = Vec::new();
            if *self.peek() != Tok::RParen {
                loop {
                    args.push(self.parse_expr()?);
                    if !self.eat(&Tok::Comma) {
                        break;
                    }
                }
            }
            self.expect(&Tok::RParen)?;
            Ok(args)
        } else if let Tok::Str(s) = self.peek().clone() {
            self.next();
            Ok(vec![Expr::Str(s)])
        } else if *self.peek() == Tok::LBrace {
            Ok(vec![self.parse_table()?])
        } else {
            Err(format!("Argüman bekleniyordu: {:?}", self.peek()))
        }
    }

    fn parse_suffixed(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;
        loop {
            match self.peek().clone() {
                Tok::ColonColon => {
                    self.next();
                    self.skip_type()?;
                }
                Tok::Dot => {
                    self.next();
                    let field = match self.next() {
                        Tok::Ident(s) => s,
                        other => return Err(format!("Alan adı bekleniyordu: {:?}", other)),
                    };
                    expr = Expr::Field(Box::new(expr), field);
                }
                Tok::LBracket => {
                    self.next();
                    let idx = self.parse_expr()?;
                    self.expect(&Tok::RBracket)?;
                    expr = Expr::Index(Box::new(expr), Box::new(idx));
                }
                Tok::Colon => {
                    self.next();
                    let method = match self.next() {
                        Tok::Ident(s) => s,
                        other => return Err(format!("Metot adı bekleniyordu: {:?}", other)),
                    };
                    let args = self.parse_args()?;
                    expr = Expr::MethodCall(Box::new(expr), method, args);
                }
                Tok::LParen | Tok::LBrace | Tok::Str(_) => {
                    let args = self.parse_args()?;
                    expr = Expr::Call(Box::new(expr), args);
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_table(&mut self) -> Result<Expr, String> {
        self.expect(&Tok::LBrace)?;
        let mut entries = Vec::new();
        while *self.peek() != Tok::RBrace && *self.peek() != Tok::Eof {
            if self.eat(&Tok::LBracket) {
                let key = self.parse_expr()?;
                self.expect(&Tok::RBracket)?;
                self.expect(&Tok::Eq)?;
                let val = self.parse_expr()?;
                entries.push((Some(key), val));
            } else if let Tok::Ident(k) = self.peek().clone() {
                if self.toks.get(self.pos + 1) == Some(&Tok::Eq) {
                    self.next();
                    self.next();
                    let val = self.parse_expr()?;
                    entries.push((Some(Expr::Str(k)), val));
                } else {
                    entries.push((None, self.parse_expr()?));
                }
            } else {
                entries.push((None, self.parse_expr()?));
            }
            if !self.eat(&Tok::Comma) && !self.eat(&Tok::Semi) {
                break;
            }
        }
        self.expect(&Tok::RBrace)?;
        Ok(Expr::Table(entries))
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match self.next() {
            Tok::Nil => Ok(Expr::Nil),
            Tok::True => Ok(Expr::Bool(true)),
            Tok::False => Ok(Expr::Bool(false)),
            Tok::Num(n) => Ok(Expr::Num(n)),
            Tok::Str(s) => Ok(Expr::Str(s)),
            Tok::DotDotDot => Ok(Expr::Varargs),
            Tok::Ident(s) => Ok(Expr::Var(s)),
            Tok::LParen => {
                let e = self.parse_expr()?;
                while self.eat(&Tok::ColonColon) {
                    self.skip_type()?;
                }
                self.expect(&Tok::RParen)?;
                Ok(e)
            }
            Tok::LBrace => {
                self.pos -= 1;
                self.parse_table()
            }
            Tok::Function => {
                let (params, has_vararg) = self.parse_params()?;
                let body = self.parse_block(&[Tok::End])?;
                self.expect(&Tok::End)?;
                Ok(Expr::Func(params, has_vararg, body))
            }
            other => Err(format!("Beklenmeyen ifade: {:?}", other)),
        }
    }
}

// ============================================================================
// 4. REGISTER-TABANLI VM BYTECODE DERLEYİCİSİ
// ============================================================================
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Op {
    LoadK = 0,
    Move = 1,
    GetGlobal = 2,
    SetGlobal = 3,
    GetUpval = 4,
    SetUpval = 5,
    NewTable = 6,
    GetTable = 7,
    SetTable = 8,
    Add = 9,
    Sub = 10,
    Mul = 11,
    Div = 12,
    Mod = 13,
    Pow = 14,
    Concat = 15,
    Eq = 16,
    Neq = 17,
    Lt = 18,
    Le = 19,
    Not = 20,
    Neg = 21,
    Len = 22,
    Jmp = 23,
    JmpIfNot = 24,
    Call = 25,
    CallMulti = 26,
    SelfCall = 27,
    Closure = 28,
    Return = 29,
    SetList = 30,
    CallVararg = 31,
    SelfCallVararg = 32,
    IterPrep = 33,
}

#[derive(Clone, Debug)]
enum Const {
    Nil,
    Bool(bool),
    Num(f64),
    Str(String),
}

#[derive(Clone, Debug)]
struct UpvalDesc {
    is_local: bool,
    idx: usize,
}

#[derive(Clone, Debug)]
struct Instr {
    op: Op,
    a: i32,
    b: i32,
    c: i32,
}

#[derive(Clone, Debug)]
struct Proto {
    num_params: usize,
    max_regs: usize,
    consts: Vec<Const>,
    code: Vec<Instr>,
    protos: Vec<Proto>,
    upvals: Vec<UpvalDesc>,
}

enum VarLoc {
    Local(usize),
    Upval(usize),
    Global,
}

struct CompilerState {
    consts: Vec<Const>,
    code: Vec<Instr>,
    protos: Vec<Proto>,
    scopes: Vec<HashMap<String, usize>>,
    upvals: Vec<UpvalDesc>,
    upval_names: HashMap<String, usize>,
    next_reg: usize,
    max_reg: usize,
    break_jumps: Vec<Vec<usize>>,
    continue_jumps: Vec<Vec<usize>>,
}

impl CompilerState {
    fn new(params: &[String]) -> Self {
        let mut scopes = vec![HashMap::new()];
        let mut next_reg = 0;
        for p in params {
            scopes[0].insert(p.clone(), next_reg);
            next_reg += 1;
        }
        Self {
            consts: Vec::new(),
            code: Vec::new(),
            protos: Vec::new(),
            scopes,
            upvals: Vec::new(),
            upval_names: HashMap::new(),
            next_reg,
            max_reg: next_reg,
            break_jumps: Vec::new(),
            continue_jumps: Vec::new(),
        }
    }

    fn alloc_reg(&mut self) -> usize {
        let r = self.next_reg;
        self.next_reg += 1;
        if self.next_reg > self.max_reg {
            self.max_reg = self.next_reg;
        }
        r
    }

    fn free_to(&mut self, reg: usize) {
        self.next_reg = reg;
    }

    fn add_const(&mut self, c: Const) -> i32 {
        for (i, existing) in self.consts.iter().enumerate() {
            let same = match (existing, &c) {
                (Const::Nil, Const::Nil) => true,
                (Const::Bool(a), Const::Bool(b)) => a == b,
                (Const::Num(a), Const::Num(b)) => a.to_bits() == b.to_bits(),
                (Const::Str(a), Const::Str(b)) => a == b,
                _ => false,
            };
            if same {
                return i as i32;
            }
        }
        let idx = self.consts.len() as i32;
        self.consts.push(c);
        idx
    }

    fn emit(&mut self, op: Op, a: i32, b: i32, c: i32) -> usize {
        let idx = self.code.len();
        self.code.push(Instr { op, a, b, c });
        idx
    }

    fn lookup_local_here(&self, name: &str) -> Option<usize> {
        for scope in self.scopes.iter().rev() {
            if let Some(&r) = scope.get(name) {
                return Some(r);
            }
        }
        None
    }

    fn into_proto(self, num_params: usize) -> Proto {
        Proto {
            num_params,
            max_regs: self.max_reg.max(num_params + 4),
            consts: self.consts,
            code: self.code,
            protos: self.protos,
            upvals: self.upvals,
        }
    }
}

struct CompilerStack {
    frames: Vec<CompilerState>,
}

impl CompilerStack {
    fn new() -> Self {
        Self {
            frames: vec![CompilerState::new(&[])],
        }
    }

    fn cur(&mut self) -> &mut CompilerState {
        self.frames.last_mut().unwrap()
    }

    fn resolve_var(&mut self, frame_idx: usize, name: &str) -> VarLoc {
        if let Some(r) = self.frames[frame_idx].lookup_local_here(name) {
            return VarLoc::Local(r);
        }
        if frame_idx == 0 {
            return VarLoc::Global;
        }
        if let Some(&uv_idx) = self.frames[frame_idx].upval_names.get(name) {
            return VarLoc::Upval(uv_idx);
        }
        let parent_loc = self.resolve_var(frame_idx - 1, name);
        match parent_loc {
            VarLoc::Local(r) => {
                let uv_idx = self.frames[frame_idx].upvals.len();
                self.frames[frame_idx].upvals.push(UpvalDesc { is_local: true, idx: r });
                self.frames[frame_idx].upval_names.insert(name.to_string(), uv_idx);
                VarLoc::Upval(uv_idx)
            }
            VarLoc::Upval(p_uv) => {
                let uv_idx = self.frames[frame_idx].upvals.len();
                self.frames[frame_idx].upvals.push(UpvalDesc { is_local: false, idx: p_uv });
                self.frames[frame_idx].upval_names.insert(name.to_string(), uv_idx);
                VarLoc::Upval(uv_idx)
            }
            VarLoc::Global => VarLoc::Global,
        }
    }

    fn compile_block(&mut self, stmts: &[Stmt]) {
        self.cur().scopes.push(HashMap::new());
        let saved_reg = self.cur().next_reg;
        for s in stmts {
            self.compile_stmt(s);
        }
        self.cur().free_to(saved_reg);
        self.cur().scopes.pop();
    }

    fn compile_func(&mut self, params: &[String], body: &[Stmt]) -> Proto {
        self.frames.push(CompilerState::new(params));
        self.compile_block(body);
        self.cur().emit(Op::Return, 0, 0, 0);
        let state = self.frames.pop().unwrap();
        state.into_proto(params.len())
    }

    fn compile_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Local(names, exprs) => {
                let mut regs = Vec::new();
                for name in names {
                    let r = self.cur().alloc_reg();
                    self.cur().scopes.last_mut().unwrap().insert(name.clone(), r);
                    regs.push(r);
                }
                if exprs.len() == 1 && names.len() > 1 {
                    if let Expr::Call(func, args) = &exprs[0] {
                        let base = self.cur().alloc_reg();
                        self.compile_expr_to(func, base);
                        for arg in args {
                            let ar = self.cur().alloc_reg();
                            self.compile_expr_to(arg, ar);
                        }
                        self.cur().emit(
                            Op::CallMulti,
                            base as i32,
                            ((args.len() as i32) << 16) | (names.len() as i32),
                            regs[0] as i32,
                        );
                        self.cur().free_to(base);
                        return;
                    }
                }
                for (i, &r) in regs.iter().enumerate() {
                    if let Some(e) = exprs.get(i) {
                        self.compile_expr_to(e, r);
                    } else {
                        let k = self.cur().add_const(Const::Nil);
                        self.cur().emit(Op::LoadK, r as i32, k, 0);
                    }
                }
            }
            Stmt::LocalFunc(name, params, _has_vararg, body) => {
                let r = self.cur().alloc_reg();
                self.cur().scopes.last_mut().unwrap().insert(name.clone(), r);
                let proto = self.compile_func(params, body);
                let p_idx = self.cur().protos.len() as i32;
                self.cur().protos.push(proto);
                self.cur().emit(Op::Closure, r as i32, p_idx, 0);
            }
            Stmt::Assign(lv, rhs) => {
                let tmp = self.cur().alloc_reg();
                self.compile_expr_to(rhs, tmp);
                match lv {
                    LValue::Var(name) => {
                        let f_idx = self.frames.len() - 1;
                        match self.resolve_var(f_idx, name) {
                            VarLoc::Local(r) => {
                                self.cur().emit(Op::Move, r as i32, tmp as i32, 0);
                            }
                            VarLoc::Upval(uv) => {
                                self.cur().emit(Op::SetUpval, tmp as i32, uv as i32, 0);
                            }
                            VarLoc::Global => {
                                let k = self.cur().add_const(Const::Str(name.clone()));
                                self.cur().emit(Op::SetGlobal, tmp as i32, k, 0);
                            }
                        }
                    }
                    LValue::Field(tbl, field) => {
                        let tr = self.cur().alloc_reg();
                        self.compile_expr_to(tbl, tr);
                        let kr = self.cur().alloc_reg();
                        let kc = self.cur().add_const(Const::Str(field.clone()));
                        self.cur().emit(Op::LoadK, kr as i32, kc, 0);
                        self.cur().emit(Op::SetTable, tr as i32, kr as i32, tmp as i32);
                    }
                    LValue::Index(tbl, key) => {
                        let tr = self.cur().alloc_reg();
                        self.compile_expr_to(tbl, tr);
                        let kr = self.cur().alloc_reg();
                        self.compile_expr_to(key, kr);
                        self.cur().emit(Op::SetTable, tr as i32, kr as i32, tmp as i32);
                    }
                }
                self.cur().free_to(tmp);
            }
            Stmt::CompoundAssign(lv, op, rhs) => {
                let read_expr = match lv {
                    LValue::Var(s) => Expr::Var(s.clone()),
                    LValue::Field(t, f) => Expr::Field(t.clone(), f.clone()),
                    LValue::Index(t, k) => Expr::Index(t.clone(), k.clone()),
                };
                let combined = Expr::Bin(Box::new(read_expr), op.clone(), Box::new(rhs.clone()));
                self.compile_stmt(&Stmt::Assign(lv.clone(), combined));
            }
            Stmt::ExprStmt(e) => {
                let tmp = self.cur().alloc_reg();
                self.compile_expr_to(e, tmp);
                self.cur().free_to(tmp);
            }
            Stmt::If(branches, else_body) => {
                let mut end_jumps = Vec::new();
                for (cond, body) in branches {
                    let cr = self.cur().alloc_reg();
                    self.compile_expr_to(cond, cr);
                    let j_false = self.cur().emit(Op::JmpIfNot, cr as i32, 0, 0);
                    self.cur().free_to(cr);
                    self.compile_block(body);
                    let j_end = self.cur().emit(Op::Jmp, 0, 0, 0);
                    end_jumps.push(j_end);
                    let target = self.cur().code.len() as i32;
                    self.cur().code[j_false].b = target - (j_false as i32) - 1;
                }
                if let Some(eb) = else_body {
                    self.compile_block(eb);
                }
                let end_pc = self.cur().code.len() as i32;
                for j in end_jumps {
                    self.cur().code[j].a = end_pc - (j as i32) - 1;
                }
            }
            Stmt::While(cond, body) => {
                let loop_start = self.cur().code.len();
                self.cur().break_jumps.push(Vec::new());
                self.cur().continue_jumps.push(Vec::new());
                let cr = self.cur().alloc_reg();
                self.compile_expr_to(cond, cr);
                let j_exit = self.cur().emit(Op::JmpIfNot, cr as i32, 0, 0);
                self.cur().free_to(cr);
                self.compile_block(body);
                let cont_pc = self.cur().code.len() as i32;
                if let Some(conts) = self.cur().continue_jumps.pop() {
                    for cj in conts {
                        self.cur().code[cj].a = (loop_start as i32) - (cj as i32) - 1;
                    }
                }
                let _ = cont_pc;
                let back_jmp = self.cur().emit(Op::Jmp, 0, 0, 0);
                self.cur().code[back_jmp].a = (loop_start as i32) - (back_jmp as i32) - 1;
                let end_pc = self.cur().code.len() as i32;
                self.cur().code[j_exit].b = end_pc - (j_exit as i32) - 1;
                if let Some(breaks) = self.cur().break_jumps.pop() {
                    for bj in breaks {
                        self.cur().code[bj].a = end_pc - (bj as i32) - 1;
                    }
                }
            }
            Stmt::Repeat(body, cond) => {
                let loop_start = self.cur().code.len();
                self.cur().break_jumps.push(Vec::new());
                self.cur().continue_jumps.push(Vec::new());
                self.compile_block(body);
                let cond_pc = self.cur().code.len() as i32;
                if let Some(conts) = self.cur().continue_jumps.pop() {
                    for cj in conts {
                        self.cur().code[cj].a = cond_pc - (cj as i32) - 1;
                    }
                }
                let cr = self.cur().alloc_reg();
                self.compile_expr_to(cond, cr);
                let j_back = self.cur().emit(Op::JmpIfNot, cr as i32, 0, 0);
                self.cur().code[j_back].b = (loop_start as i32) - (j_back as i32) - 1;
                self.cur().free_to(cr);
                let end_pc = self.cur().code.len() as i32;
                if let Some(breaks) = self.cur().break_jumps.pop() {
                    for bj in breaks {
                        self.cur().code[bj].a = end_pc - (bj as i32) - 1;
                    }
                }
            }
            Stmt::ForNum(var, start, end, step, body) => {
                let saved = self.cur().next_reg;
                let r_idx = self.cur().alloc_reg();
                let r_lim = self.cur().alloc_reg();
                let r_step = self.cur().alloc_reg();
                self.compile_expr_to(start, r_idx);
                self.compile_expr_to(end, r_lim);
                if let Some(st) = step {
                    self.compile_expr_to(st, r_step);
                } else {
                    let k1 = self.cur().add_const(Const::Num(1.0));
                    self.cur().emit(Op::LoadK, r_step as i32, k1, 0);
                }

                // Negatif adım desteği (for i = #t, 1, -1 do)
                let r_zero = self.cur().alloc_reg();
                let k0 = self.cur().add_const(Const::Num(0.0));
                self.cur().emit(Op::LoadK, r_zero as i32, k0, 0);

                self.cur().scopes.push(HashMap::new());
                self.cur().scopes.last_mut().unwrap().insert(var.clone(), r_idx);
                self.cur().break_jumps.push(Vec::new());
                self.cur().continue_jumps.push(Vec::new());

                let loop_start = self.cur().code.len();
                let r_is_neg = self.cur().alloc_reg();
                self.cur().emit(Op::Lt, r_is_neg as i32, r_step as i32, r_zero as i32);
                let j_neg = self.cur().emit(Op::JmpIfNot, r_is_neg as i32, 0, 0);
                // step < 0 -> r_lim <= r_idx
                let r_cond = self.cur().alloc_reg();
                self.cur().emit(Op::Le, r_cond as i32, r_lim as i32, r_idx as i32);
                let j_after_pos = self.cur().emit(Op::Jmp, 0, 0, 0);
                let pos_pc = self.cur().code.len() as i32;
                self.cur().code[j_neg].b = pos_pc - (j_neg as i32) - 1;
                // step >= 0 -> r_idx <= r_lim
                self.cur().emit(Op::Le, r_cond as i32, r_idx as i32, r_lim as i32);
                let check_pc = self.cur().code.len() as i32;
                self.cur().code[j_after_pos].a = check_pc - (j_after_pos as i32) - 1;

                let j_exit = self.cur().emit(Op::JmpIfNot, r_cond as i32, 0, 0);
                self.cur().free_to(r_is_neg);

                self.compile_block(body);

                let step_pc = self.cur().code.len() as i32;
                if let Some(conts) = self.cur().continue_jumps.pop() {
                    for cj in conts {
                        self.cur().code[cj].a = step_pc - (cj as i32) - 1;
                    }
                }
                self.cur().emit(Op::Add, r_idx as i32, r_idx as i32, r_step as i32);
                let j_back = self.cur().emit(Op::Jmp, 0, 0, 0);
                self.cur().code[j_back].a = (loop_start as i32) - (j_back as i32) - 1;

                let end_pc = self.cur().code.len() as i32;
                self.cur().code[j_exit].b = end_pc - (j_exit as i32) - 1;
                if let Some(breaks) = self.cur().break_jumps.pop() {
                    for bj in breaks {
                        self.cur().code[bj].a = end_pc - (bj as i32) - 1;
                    }
                }
                self.cur().scopes.pop();
                self.cur().free_to(saved);
            }
            Stmt::ForIn(vars, iters, body) => {
                let saved = self.cur().next_reg;
                let r_f = self.cur().alloc_reg();
                let r_s = self.cur().alloc_reg();
                let r_var = self.cur().alloc_reg();
                if iters.len() == 1 {
                    if let Expr::Call(func, args) = &iters[0] {
                        let base = self.cur().alloc_reg();
                        self.compile_expr_to(func, base);
                        for arg in args {
                            let ar = self.cur().alloc_reg();
                            self.compile_expr_to(arg, ar);
                        }
                        self.cur().emit(Op::CallMulti, base as i32, ((args.len() as i32) << 16) | 3, r_f as i32);
                        self.cur().free_to(base);
                    } else {
                        self.compile_expr_to(&iters[0], r_f);
                        // Luau genelleştirilmiş iterasyon: tablo verilmişse next, tbl, nil hazırla
                        self.cur().emit(Op::IterPrep, r_f as i32, 0, 0);
                    }
                } else {
                    self.compile_expr_to(&iters[0], r_f);
                    if let Some(e1) = iters.get(1) { self.compile_expr_to(e1, r_s); }
                    if let Some(e2) = iters.get(2) { self.compile_expr_to(e2, r_var); }
                }

                self.cur().scopes.push(HashMap::new());
                let mut v_regs = Vec::new();
                for v in vars {
                    let vr = self.cur().alloc_reg();
                    self.cur().scopes.last_mut().unwrap().insert(v.clone(), vr);
                    v_regs.push(vr);
                }
                self.cur().break_jumps.push(Vec::new());
                self.cur().continue_jumps.push(Vec::new());

                let loop_start = self.cur().code.len();
                let call_base = self.cur().alloc_reg();
                self.cur().emit(Op::Move, call_base as i32, r_f as i32, 0);
                let a1 = self.cur().alloc_reg();
                self.cur().emit(Op::Move, a1 as i32, r_s as i32, 0);
                let a2 = self.cur().alloc_reg();
                self.cur().emit(Op::Move, a2 as i32, r_var as i32, 0);
                self.cur().emit(Op::CallMulti, call_base as i32, (2 << 16) | (vars.len() as i32), v_regs[0] as i32);
                self.cur().free_to(call_base);

                let r_nil = self.cur().alloc_reg();
                let knil = self.cur().add_const(Const::Nil);
                self.cur().emit(Op::LoadK, r_nil as i32, knil, 0);
                let r_cond = self.cur().alloc_reg();
                self.cur().emit(Op::Neq, r_cond as i32, v_regs[0] as i32, r_nil as i32);
                let j_exit = self.cur().emit(Op::JmpIfNot, r_cond as i32, 0, 0);
                self.cur().free_to(r_nil);

                self.cur().emit(Op::Move, r_var as i32, v_regs[0] as i32, 0);
                self.compile_block(body);

                let cont_pc = self.cur().code.len() as i32;
                if let Some(conts) = self.cur().continue_jumps.pop() {
                    for cj in conts {
                        self.cur().code[cj].a = (loop_start as i32) - (cj as i32) - 1;
                    }
                }
                let _ = cont_pc;

                let j_back = self.cur().emit(Op::Jmp, 0, 0, 0);
                self.cur().code[j_back].a = (loop_start as i32) - (j_back as i32) - 1;

                let end_pc = self.cur().code.len() as i32;
                self.cur().code[j_exit].b = end_pc - (j_exit as i32) - 1;
                if let Some(breaks) = self.cur().break_jumps.pop() {
                    for bj in breaks {
                        self.cur().code[bj].a = end_pc - (bj as i32) - 1;
                    }
                }
                self.cur().scopes.pop();
                self.cur().free_to(saved);
            }
            Stmt::Return(exprs) => {
                if exprs.is_empty() {
                    self.cur().emit(Op::Return, 0, 0, 0);
                } else {
                    let base = self.cur().next_reg;
                    for e in exprs {
                        let r = self.cur().alloc_reg();
                        self.compile_expr_to(e, r);
                    }
                    self.cur().emit(Op::Return, base as i32, exprs.len() as i32, 0);
                    self.cur().free_to(base);
                }
            }
            Stmt::Break => {
                let j = self.cur().emit(Op::Jmp, 0, 0, 0);
                if let Some(top) = self.cur().break_jumps.last_mut() {
                    top.push(j);
                }
            }
            Stmt::Continue => {
                let j = self.cur().emit(Op::Jmp, 0, 0, 0);
                if let Some(top) = self.cur().continue_jumps.last_mut() {
                    top.push(j);
                }
            }
        }
    }

    fn compile_expr_to(&mut self, expr: &Expr, dst: usize) {
        let saved = self.cur().next_reg;
        match expr {
            Expr::Nil => {
                let k = self.cur().add_const(Const::Nil);
                self.cur().emit(Op::LoadK, dst as i32, k, 0);
            }
            Expr::Bool(b) => {
                let k = self.cur().add_const(Const::Bool(*b));
                self.cur().emit(Op::LoadK, dst as i32, k, 0);
            }
            Expr::Num(n) => {
                let k = self.cur().add_const(Const::Num(*n));
                self.cur().emit(Op::LoadK, dst as i32, k, 0);
            }
            Expr::Str(s) => {
                let k = self.cur().add_const(Const::Str(s.clone()));
                self.cur().emit(Op::LoadK, dst as i32, k, 0);
            }
            Expr::Varargs => {
                // Tek başına ifade olarak `...`
                let k = self.cur().add_const(Const::Nil);
                self.cur().emit(Op::LoadK, dst as i32, k, 0);
            }
            Expr::Var(name) => {
                let f_idx = self.frames.len() - 1;
                match self.resolve_var(f_idx, name) {
                    VarLoc::Local(r) => {
                        if r != dst {
                            self.cur().emit(Op::Move, dst as i32, r as i32, 0);
                        }
                    }
                    VarLoc::Upval(uv) => {
                        self.cur().emit(Op::GetUpval, dst as i32, uv as i32, 0);
                    }
                    VarLoc::Global => {
                        let k = self.cur().add_const(Const::Str(name.clone()));
                        self.cur().emit(Op::GetGlobal, dst as i32, k, 0);
                    }
                }
            }
            Expr::Un(op, inner) => {
                let r = self.cur().alloc_reg();
                self.compile_expr_to(inner, r);
                let opc = match op {
                    UnOp::Neg => Op::Neg,
                    UnOp::Not => Op::Not,
                    UnOp::Len => Op::Len,
                };
                self.cur().emit(opc, dst as i32, r as i32, 0);
            }
            Expr::Bin(lhs, op, rhs) => {
                match op {
                    BinOp::And => {
                        self.compile_expr_to(lhs, dst);
                        let j = self.cur().emit(Op::JmpIfNot, dst as i32, 0, 0);
                        self.compile_expr_to(rhs, dst);
                        let end_pc = self.cur().code.len() as i32;
                        self.cur().code[j].b = end_pc - (j as i32) - 1;
                    }
                    BinOp::Or => {
                        self.compile_expr_to(lhs, dst);
                        let j_skip = self.cur().emit(Op::JmpIfNot, dst as i32, 0, 0);
                        let j_end = self.cur().emit(Op::Jmp, 0, 0, 0);
                        let next_pc = self.cur().code.len() as i32;
                        self.cur().code[j_skip].b = next_pc - (j_skip as i32) - 1;
                        self.compile_expr_to(rhs, dst);
                        let end_pc = self.cur().code.len() as i32;
                        self.cur().code[j_end].a = end_pc - (j_end as i32) - 1;
                    }
                    _ => {
                        let rl = self.cur().alloc_reg();
                        let rr = self.cur().alloc_reg();
                        self.compile_expr_to(lhs, rl);
                        self.compile_expr_to(rhs, rr);
                        match op {
                            BinOp::Gt => { self.cur().emit(Op::Lt, dst as i32, rr as i32, rl as i32); }
                            BinOp::Ge => { self.cur().emit(Op::Le, dst as i32, rr as i32, rl as i32); }
                            _ => {
                                let opc = match op {
                                    BinOp::Add => Op::Add,
                                    BinOp::Sub => Op::Sub,
                                    BinOp::Mul => Op::Mul,
                                    BinOp::Div => Op::Div,
                                    BinOp::Mod => Op::Mod,
                                    BinOp::Pow => Op::Pow,
                                    BinOp::Concat => Op::Concat,
                                    BinOp::Eq => Op::Eq,
                                    BinOp::Neq => Op::Neq,
                                    BinOp::Lt => Op::Lt,
                                    BinOp::Le => Op::Le,
                                    _ => unreachable!(),
                                };
                                self.cur().emit(opc, dst as i32, rl as i32, rr as i32);
                            }
                        }
                    }
                }
            }
            Expr::Field(tbl, field) => {
                let tr = self.cur().alloc_reg();
                self.compile_expr_to(tbl, tr);
                let kr = self.cur().alloc_reg();
                let kc = self.cur().add_const(Const::Str(field.clone()));
                self.cur().emit(Op::LoadK, kr as i32, kc, 0);
                self.cur().emit(Op::GetTable, dst as i32, tr as i32, kr as i32);
            }
            Expr::Index(tbl, key) => {
                let tr = self.cur().alloc_reg();
                self.compile_expr_to(tbl, tr);
                let kr = self.cur().alloc_reg();
                self.compile_expr_to(key, kr);
                self.cur().emit(Op::GetTable, dst as i32, tr as i32, kr as i32);
            }
            Expr::Call(func, args) => {
                let has_va = matches!(args.last(), Some(Expr::Varargs));
                let fixed_n = if has_va { args.len() - 1 } else { args.len() };
                let base = self.cur().alloc_reg();
                self.compile_expr_to(func, base);
                for arg in &args[..fixed_n] {
                    let ar = self.cur().alloc_reg();
                    self.compile_expr_to(arg, ar);
                }
                if has_va {
                    self.cur().emit(Op::CallVararg, base as i32, fixed_n as i32, dst as i32);
                } else {
                    self.cur().emit(Op::Call, base as i32, fixed_n as i32, dst as i32);
                }
            }
            Expr::MethodCall(obj, method, args) => {
                let has_va = matches!(args.last(), Some(Expr::Varargs));
                let fixed_n = if has_va { args.len() - 1 } else { args.len() };
                let base = self.cur().alloc_reg();
                self.compile_expr_to(obj, base);
                let _self_slot = self.cur().alloc_reg();
                for arg in &args[..fixed_n] {
                    let ar = self.cur().alloc_reg();
                    self.compile_expr_to(arg, ar);
                }
                let mk = self.cur().add_const(Const::Str(method.clone()));
                if has_va {
                    self.cur().emit(Op::SelfCallVararg, base as i32, mk, fixed_n as i32);
                } else {
                    self.cur().emit(Op::SelfCall, base as i32, mk, fixed_n as i32);
                }
                self.cur().emit(Op::Move, dst as i32, base as i32, 0);
            }
            Expr::Table(entries) => {
                self.cur().emit(Op::NewTable, dst as i32, 0, 0);
                let mut array_idx = 1i32;
                for (k_opt, v) in entries {
                    let vr = self.cur().alloc_reg();
                    self.compile_expr_to(v, vr);
                    if let Some(k) = k_opt {
                        let kr = self.cur().alloc_reg();
                        self.compile_expr_to(k, kr);
                        self.cur().emit(Op::SetTable, dst as i32, kr as i32, vr as i32);
                    } else {
                        self.cur().emit(Op::SetList, dst as i32, array_idx, vr as i32);
                        array_idx += 1;
                    }
                    self.cur().free_to(vr);
                }
            }
            Expr::Func(params, _has_vararg, body) => {
                let proto = self.compile_func(params, body);
                let p_idx = self.cur().protos.len() as i32;
                self.cur().protos.push(proto);
                self.cur().emit(Op::Closure, dst as i32, p_idx, 0);
            }
        }
        self.cur().free_to(saved);
    }
}

// ============================================================================
// 5. GOD-LEVEL OBFUSCATOR & ŞİFRELİ LUAU VM ÜRETİCİ
// ============================================================================
pub struct ObfOptions {
    pub seed: u64,
    pub encrypt_constants: bool,
    pub opaque_predicates: bool,
    pub anti_tamper: bool,
}

pub struct ObfStats {
    pub opcode_count: usize,
    pub const_count: usize,
    pub proto_count: usize,
    pub output_bytes: usize,
}

fn count_proto_stats(p: &Proto) -> (usize, usize, usize) {
    let mut ops = p.code.len();
    let mut consts = p.consts.len();
    let mut protos = 1;
    for sub in &p.protos {
        let (so, sc, sp) = count_proto_stats(sub);
        ops += so;
        consts += sc;
        protos += sp;
    }
    (ops, consts, protos)
}

fn encrypt_bytes_hex(bytes: &[u8], key: u8, rng_seed: u32) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    let mut k = key;
    for (idx, &b) in bytes.iter().enumerate() {
        let mask = k.wrapping_add(((idx as u32).wrapping_mul(rng_seed | 1) & 0xFF) as u8);
        let enc = b ^ mask;
        out.push_str(&format!("{:02x}", enc));
        k = k.wrapping_mul(73).wrapping_add(41);
    }
    out
}

fn serialize_proto(
    p: &Proto,
    op_map: &[u8; 34],
    str_key: u8,
    str_seed: u32,
    ins_key: i32,
    encrypt_consts: bool,
) -> String {
    let mut out = String::new();
    out.push('{');
    out.push_str(&format!("{},{},{{", p.num_params, p.max_regs));

    for (i, c) in p.consts.iter().enumerate() {
        if i > 0 { out.push(','); }
        match c {
            Const::Nil => out.push_str("{0}"),
            Const::Bool(b) => out.push_str(if *b { "{1,true}" } else { "{1,false}" }),
            Const::Num(n) => {
                if encrypt_consts {
                    let s = if n.fract() == 0.0 && n.abs() < 1e12 {
                        format!("{}", *n as i64)
                    } else {
                        format!("{}", n)
                    };
                    let hex = encrypt_bytes_hex(s.as_bytes(), str_key, str_seed);
                    out.push_str(&format!("{{5,\"{}\"}}", hex));
                } else {
                    out.push_str(&format!("{{2,{}}}", n));
                }
            }
            Const::Str(s) => {
                if encrypt_consts {
                    let hex = encrypt_bytes_hex(s.as_bytes(), str_key, str_seed);
                    out.push_str(&format!("{{3,\"{}\"}}", hex));
                } else {
                    let escaped = s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
                    out.push_str(&format!("{{4,\"{}\"}}", escaped));
                }
            }
        }
    }
    out.push_str("},{");

    for (pc, ins) in p.code.iter().enumerate() {
        if pc > 0 { out.push(','); }
        let mapped_op = op_map[ins.op as usize] as i32;
        let mask = (ins_key.wrapping_add(pc as i32 * 13)) & 0xFF;
        out.push_str(&format!("{{{},{},{},{}}}", mapped_op ^ mask, ins.a, ins.b, ins.c));
    }
    out.push_str("},{");

    for (i, sub) in p.protos.iter().enumerate() {
        if i > 0 { out.push(','); }
        out.push_str(&serialize_proto(sub, op_map, str_key, str_seed, ins_key, encrypt_consts));
    }
    out.push_str("},{");

    for (i, uv) in p.upvals.iter().enumerate() {
        if i > 0 { out.push(','); }
        out.push_str(&format!("{{{},{}}}", if uv.is_local { 1 } else { 0 }, uv.idx));
    }
    out.push_str("}}");
    out
}

pub fn obfuscate_luau(src: &str, opts: ObfOptions) -> Result<(String, ObfStats), String> {
    let toks = lex(src)?;
    let mut parser = Parser::new(toks);
    let ast = parser.parse_block(&[Tok::Eof])?;

    let mut comp = CompilerStack::new();
    comp.compile_block(&ast);
    comp.cur().emit(Op::Return, 0, 0, 0);
    let main_proto = comp.frames.pop().unwrap().into_proto(0);

    let (opcode_count, const_count, proto_count) = count_proto_stats(&main_proto);

    let mut rng = Rng::new(opts.seed);

    let mut pool: Vec<u8> = (10..=245).collect();
    rng.shuffle(&mut pool);
    let mut op_map = [0u8; 34];
    for i in 0..34 {
        op_map[i] = pool[i];
    }
    let junk_ops = [pool[34], pool[35], pool[36], pool[37]];

    let str_key = rng.next_u8() | 1;
    let str_seed = rng.next_u32();
    let ins_key = (rng.next_u32() & 0x7FFF) as i32;

    let v_vm = rng.gen_ident(8);
    let v_proto = rng.gen_ident(7);
    let v_env = rng.gen_ident(6);
    let v_upv = rng.gen_ident(6);
    let v_regs = rng.gen_ident(7);
    let v_pc = rng.gen_ident(6);
    let v_ins = rng.gen_ident(7);
    let v_op = rng.gen_ident(6);
    let v_a = rng.gen_ident(5);
    let v_b = rng.gen_ident(5);
    let v_c = rng.gen_ident(5);
    let v_consts = rng.gen_ident(7);
    let v_code = rng.gen_ident(6);
    let v_dec = rng.gen_ident(7);
    let v_bxor = rng.gen_ident(6);
    let v_unpack = rng.gen_ident(7);
    let v_blob = rng.gen_ident(8);
    let v_vargs = rng.gen_ident(6);

    let serialized = serialize_proto(
        &main_proto,
        &op_map,
        str_key,
        str_seed,
        ins_key,
        opts.encrypt_constants,
    );

    let mut luau = String::new();
    luau.push_str("--[[ God-Level Luau VM Obfuscator v3 | Saf Rust Motoru ]]\n");
    luau.push_str("return (function(...)\n");

    if opts.anti_tamper {
        let guard_val = (rng.next_u32() % 9000 + 1000) as i32;
        luau.push_str(&format!(
            "if not string or not string.char or not table.concat or ({g} * {g} + 1) % 2 == 9 then return end\n",
            g = guard_val
        ));
    }

    luau.push_str(&format!(
        "local {bxor}=bit32 and bit32.bxor or function(a,b) local r,p=0,1 while a>0 or b>0 do local ra,rb=a%2,b%2 if ra~=rb then r=r+p end a=(a-ra)/2 b=(b-rb)/2 p=p*2 end return r end\n",
        bxor = v_bxor
    ));
    luau.push_str(&format!("local {unp}=table.unpack or unpack\n", unp = v_unpack));

    luau.push_str(&format!(
        "local function {dec}(h) local k,s={k},{s} local out={{}} local n=1 for i=1,#h,2 do local byte=tonumber(string.sub(h,i,i+1),16) local m=(k+((n-1)*s)%256)%256 out[n]=string.char({bxor}(byte,m)) k=(k*73+41)%256 n=n+1 end return table.concat(out) end\n",
        dec = v_dec, k = str_key, s = str_seed | 1, bxor = v_bxor
    ));

    let decoy_hex = encrypt_bytes_hex(b"AuthToken_0x99F1_Verified", str_key, str_seed);
    luau.push_str(&format!("local _decoy_pool={{\"{}\"}}\n", decoy_hex));
    luau.push_str(&format!("local {blob}={ser}\n", blob = v_blob, ser = serialized));

    luau.push_str(&format!(
        "local function {vm}({pr},{ev},{uv},...)\n\
local {rg}={{}}\n\
local _an=select('#',...) local _args={{...}}\n\
for i=1,{pr}[1] do {rg}[i-1]=_args[i] end\n\
local {va}={{n=math.max(0,_an-{pr}[1])}} for i=1,{va}.n do {va}[i]=_args[{pr}[1]+i] end\n\
local {cs}={{}}\n\
for i=1,#{pr}[3] do local e={pr}[3][i] if e[1]==0 then {cs}[i-1]=nil elseif e[1]==1 then {cs}[i-1]=e[2] elseif e[1]==2 then {cs}[i-1]=e[2] elseif e[1]==3 then {cs}[i-1]={dec}(e[2]) elseif e[1]==5 then {cs}[i-1]=tonumber({dec}(e[2])) else {cs}[i-1]=e[2] end end\n\
local {cd}={pr}[4]\n\
local {pc}=1\n\
while {pc}<=#{cd} do\n\
local {ins}={cd}[{pc}]\n\
local {op}={bxor}({ins}[1],({ik}+({pc}-1)*13)%256)\n\
local {a},{b},{c}={ins}[2],{ins}[3],{ins}[4]\n\
{pc}={pc}+1\n",
        vm = v_vm, pr = v_proto, ev = v_env, uv = v_upv, rg = v_regs, va = v_vargs, cs = v_consts,
        dec = v_dec, cd = v_code, pc = v_pc, ins = v_ins, op = v_op,
        bxor = v_bxor, ik = ins_key, a = v_a, b = v_b, c = v_c
    ));

    let mut handlers: Vec<(u8, String)> = vec![
        (op_map[Op::LoadK as usize], format!("{rg}[{a}]={cs}[{b}]", rg=v_regs, a=v_a, cs=v_consts, b=v_b)),
        (op_map[Op::Move as usize], format!("{rg}[{a}]={rg}[{b}]", rg=v_regs, a=v_a, b=v_b)),
        (op_map[Op::GetGlobal as usize], format!("{rg}[{a}]={ev}[{cs}[{b}]]", rg=v_regs, a=v_a, ev=v_env, cs=v_consts, b=v_b)),
        (op_map[Op::SetGlobal as usize], format!("{ev}[{cs}[{b}]]={rg}[{a}]", ev=v_env, cs=v_consts, b=v_b, rg=v_regs, a=v_a)),
        (op_map[Op::GetUpval as usize], format!("{rg}[{a}]={uv}[{b}+1][1][{uv}[{b}+1][2]]", rg=v_regs, a=v_a, uv=v_upv, b=v_b)),
        (op_map[Op::SetUpval as usize], format!("{uv}[{b}+1][1][{uv}[{b}+1][2]]={rg}[{a}]", uv=v_upv, b=v_b, rg=v_regs, a=v_a)),
        (op_map[Op::NewTable as usize], format!("{rg}[{a}]={{}}", rg=v_regs, a=v_a)),
        (op_map[Op::GetTable as usize], format!("{rg}[{a}]={rg}[{b}][{rg}[{c}]]", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::SetTable as usize], format!("{rg}[{a}][{rg}[{b}]]={rg}[{c}]", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::SetList as usize], format!("{rg}[{a}][{b}]={rg}[{c}]", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::Add as usize], format!("{rg}[{a}]={rg}[{b}]+{rg}[{c}]", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::Sub as usize], format!("{rg}[{a}]={rg}[{b}]-{rg}[{c}]", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::Mul as usize], format!("{rg}[{a}]={rg}[{b}]*{rg}[{c}]", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::Div as usize], format!("{rg}[{a}]={rg}[{b}]/{rg}[{c}]", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::Mod as usize], format!("{rg}[{a}]={rg}[{b}]%{rg}[{c}]", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::Pow as usize], format!("{rg}[{a}]={rg}[{b}]^{rg}[{c}]", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::Concat as usize], format!("{rg}[{a}]=tostring({rg}[{b}])..tostring({rg}[{c}])", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::Eq as usize], format!("{rg}[{a}]=({rg}[{b}]=={rg}[{c}])", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::Neq as usize], format!("{rg}[{a}]=({rg}[{b}]~={rg}[{c}])", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::Lt as usize], format!("{rg}[{a}]=({rg}[{b}]<{rg}[{c}])", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::Le as usize], format!("{rg}[{a}]=({rg}[{b}]<={rg}[{c}])", rg=v_regs, a=v_a, b=v_b, c=v_c)),
        (op_map[Op::Not as usize], format!("{rg}[{a}]=not {rg}[{b}]", rg=v_regs, a=v_a, b=v_b)),
        (op_map[Op::Neg as usize], format!("{rg}[{a}]=-{rg}[{b}]", rg=v_regs, a=v_a, b=v_b)),
        (op_map[Op::Len as usize], format!("{rg}[{a}]=#{rg}[{b}]", rg=v_regs, a=v_a, b=v_b)),
        (op_map[Op::Jmp as usize], format!("{pc}={pc}+{a}", pc=v_pc, a=v_a)),
        (op_map[Op::JmpIfNot as usize], format!("if not {rg}[{a}] then {pc}={pc}+{b} end", rg=v_regs, a=v_a, pc=v_pc, b=v_b)),
        (op_map[Op::Call as usize], format!("local _ca={{}} for i=1,{b} do _ca[i]={rg}[{a}+i] end {rg}[{c}]={rg}[{a}]({unp}(_ca,1,{b}))", b=v_b, rg=v_regs, a=v_a, c=v_c, unp=v_unpack)),
        (op_map[Op::CallVararg as usize], format!("local _ca={{}} for i=1,{b} do _ca[i]={rg}[{a}+i] end for i=1,{va}.n do _ca[{b}+i]={va}[i] end {rg}[{c}]={rg}[{a}]({unp}(_ca,1,{b}+{va}.n))", b=v_b, rg=v_regs, a=v_a, c=v_c, va=v_vargs, unp=v_unpack)),
        (op_map[Op::CallMulti as usize], format!("local _na=math.floor({b}/65536) local _nw={b}%65536 local _ca={{}} for i=1,_na do _ca[i]={rg}[{a}+i] end local _mr={{ {rg}[{a}]({unp}(_ca,1,_na)) }} for i=0,_nw-1 do {rg}[{c}+i]=_mr[i+1] end", b=v_b, rg=v_regs, a=v_a, c=v_c, unp=v_unpack)),
        (op_map[Op::SelfCall as usize], format!("local _obj={rg}[{a}] local _sa={{}} for i=1,{c} do _sa[i]={rg}[{a}+1+i] end {rg}[{a}]=_obj[{cs}[{b}]](_obj,{unp}(_sa,1,{c}))", rg=v_regs, a=v_a, c=v_c, cs=v_consts, b=v_b, unp=v_unpack)),
        (op_map[Op::SelfCallVararg as usize], format!("local _obj={rg}[{a}] local _sa={{}} for i=1,{c} do _sa[i]={rg}[{a}+1+i] end for i=1,{va}.n do _sa[{c}+i]={va}[i] end {rg}[{a}]=_obj[{cs}[{b}]](_obj,{unp}(_sa,1,{c}+{va}.n))", rg=v_regs, a=v_a, c=v_c, cs=v_consts, b=v_b, va=v_vargs, unp=v_unpack)),
        (op_map[Op::IterPrep as usize], format!("if type({rg}[{a}])=='table' then {rg}[{a}+1]={rg}[{a}] {rg}[{a}]=next {rg}[{a}+2]=nil end", rg=v_regs, a=v_a)),
        (op_map[Op::Closure as usize], format!("local _sp={pr}[5][{b}+1] local _nuv={{}} for i=1,#_sp[6] do local d=_sp[6][i] if d[1]==1 then _nuv[i]={{{rg},d[2]}} else _nuv[i]={uv}[d[2]+1] end end {rg}[{a}]=function(...) return {vm}(_sp,{ev},_nuv,...) end", pr=v_proto, b=v_b, rg=v_regs, uv=v_upv, a=v_a, vm=v_vm, ev=v_env)),
        (op_map[Op::Return as usize], format!("if {b}==0 then return elseif {b}==1 then return {rg}[{a}] else local _rt={{}} for i=0,{b}-1 do _rt[i+1]={rg}[{a}+i] end return {unp}(_rt,1,{b}) end", b=v_b, rg=v_regs, a=v_a, unp=v_unpack)),
        (junk_ops[0], format!("{rg}[{a}]={bxor}({a},{b})+{c}", rg=v_regs, a=v_a, bxor=v_bxor, b=v_b, c=v_c)),
        (junk_ops[1], format!("{pc}={pc}+0", pc=v_pc)),
        (junk_ops[2], format!("{rg}[{a}]=_decoy_pool[1]", rg=v_regs, a=v_a)),
        (junk_ops[3], format!("{rg}[{a}]=({b}*{c})%255", rg=v_regs, a=v_a, b=v_b, c=v_c)),
    ];

    rng.shuffle(&mut handlers);

    for (idx, (code_val, body)) in handlers.iter().enumerate() {
        let kw = if idx == 0 { "if" } else { "elseif" };
        if opts.opaque_predicates && idx % 3 == 0 {
            let k = (rng.next_u32() % 50 + 3) as i32;
            luau.push_str(&format!(
                "{kw} {op}=={val} and ({k}*{k}+2)>=0 then {body}\n",
                kw = kw, op = v_op, val = code_val, k = k, body = body
            ));
        } else {
            luau.push_str(&format!(
                "{kw} {op}=={val} then {body}\n",
                kw = kw, op = v_op, val = code_val, body = body
            ));
        }
    }
    luau.push_str("end\nend\nend\n");
    luau.push_str(&format!(
        "local _g=(getfenv and getfenv(0)) or _ENV or _G\nreturn {vm}({blob},_g,{{}},...)\nend)(...)\n",
        vm = v_vm, blob = v_blob
    ));

    let stats = ObfStats {
        opcode_count,
        const_count,
        proto_count,
        output_bytes: luau.len(),
    };
    Ok((luau, stats))
}
