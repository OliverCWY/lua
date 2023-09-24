use std::fmt;
use std::io::{Read, Seek, SeekFrom};
use log::debug;
use parse_number::{parse_number, Number};

#[derive(Debug, PartialEq)]
pub enum Token {
    // keywords
    And,    Break,  Do,     Else,   Elseif, End,
    False,  For,    Function, Goto, If,     In,
    Local,  Nil,    Not,    Or,     Repeat, Return,
    Then,   True,   Until,  While,

 // +       -       *       /       %       ^       #
    Add,    Sub,    Mul,    Div,    Mod,    Pow,    Len,
 // &       ~       |       <<      >>      //
    BitAnd, BitXor, BitOr,  ShiftL, ShiftR, Idiv,
 // ==       ~=     <=      >=      <       >        =
    Equal,  NotEq,  LesEq,  GreEq,  Less,   Greater, Assign,
 // (       )       {       }       [       ]       ::
    ParL,   ParR,   CurlyL, CurlyR, SqurL,  SqurR,  DoubColon,
 // ;               :       ,       .       ..      ...
    SemiColon,      Colon,  Comma,  Dot,    Concat, Dots,

    // constant values
    Int(i64),
    Float(f64),
    String(String),

    // name of variables or table keys
    Name(String),
    EoF
}


impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name(n) => write!(f, "[Name {n}]"),
            Self::String(s) => write!(f, "[String {s}]"),
            Self::Int(n) => write!(f, "[Int {n}]"),
            Self::Float(n) => write!(f, "[Float {n}]"),
            t => write!(f, "[Token {t:?}]")
        }
    }
}

#[derive(Debug)]
pub struct Lex<T: Read + Seek> {
    input: T
}

impl<T: Read + Seek> Lex<T> {
    pub fn new(input: T) -> Self {
        Lex {
            input,
        }
    }

    fn next_char(&mut self) -> char {
        
        let mut buf: [u8; 1] = [0];
        match self.input.read(&mut buf) {
            Ok(0) => '\0',
            Ok(1) => buf[0] as char,
            Ok(_) => unreachable!(),
            Err(e) => panic!("{e:?}")
        }
    }

    fn put_back_char(&mut self) {
        self.input.seek(SeekFrom::Current(-1)).unwrap();
    }

    fn read_string(&mut self, start: char) -> Token {

        let mut string = Vec::new();

        loop {
            match self.next_char() {
                '\0' | '\n' | '\r' => panic!("Unfinished string {start}{}", String::from_utf8(string).unwrap()),
                ch @ ('\'' | '"') => if ch == start {break Token::String(String::from_utf8(string).unwrap())} else {string.push(ch as u8)},
                '\\' => match self.next_char() {
                    'n' => string.push('\n' as u8),
                    'r' => string.push('\r' as u8),
                    't' => string.push('\t' as u8),
                    ch => panic!("Unexpected escape char: \\{ch}")
                }
                ch => string.push(ch as u8)
            }
        }
    }

    fn read_name(&mut self, start: char) -> Token {
        let mut string = vec![start as u8];
        loop {
            match self.next_char() {
                '\'' | '"' => panic!("Unexpected char after {}", String::from_utf8(string).unwrap()),
                ch @ ('0'..='9' | 'a'..='z' | 'A'..='Z') => string.push(ch as u8),
                _ => {
                    self.put_back_char();
                    break;
                }
            }
        };
        let string = String::from_utf8(string).unwrap();
        match &string as &str {
            "and"       => Token::And,
            "break"     => Token::Break,
            "do"        => Token::Do,
            "else"      => Token::Else,
            "elseif"    => Token::Elseif,
            "end"       => Token::End,
            "false"     => Token::False,
            "for"       => Token::For,
            "function"  => Token::Function,
            "goto"      => Token::Goto,
            "if"        => Token::If,
            "in"        => Token::In,
            "local"     => Token::Local,
            "nil"       => Token::Nil,
            "not"       => Token::Not,
            "or"        => Token::Or,
            "repeat"    => Token::Repeat,
            "return"    => Token::Return,
            "then"      => Token::Then,
            "true"      => Token::True,
            "until"     => Token::Until,
            "while"     => Token::While,
            _           => Token::Name(string)
        }
    }

    fn read_number(&mut self, start: char) -> Token {
        let mut number = vec![start as u8];
        let mut last_is_e = false;
        loop {
            match self.next_char() {
                '\0' => break,
                ch => {
                    match ch {
                        '0'..='9' | 'a'..='f' | 'A'..='F' | '.' | 'x' | 'o' => (),
                        '+' | '-' if last_is_e => (),
                        _ => {
                            self.put_back_char();
                            break;
                        }
                    }
                    number.push(ch as u8);
                    last_is_e = ch == 'e';
                }
            }
        }
        let number = String::from_utf8(number).unwrap();
        match parse_number(&number) {
            Ok(Number::Int(n)) => Token::Int(n),
            Ok(Number::Float(n)) => Token::Float(n),
            Err(_) => panic!("Invalid number: {number}")
        }
    }
    
    fn check_ahead(&mut self, default: Token, next_char: char, matched: Token) -> Token {
        if self.next_char() == next_char {
            matched
        } else {
            self.put_back_char();
            default
        }
    }

    fn check_ahead2(&mut self, default: Token, char1: char, matched1: Token, char2: char, matched2: Token) -> Token {
        let next = self.next_char();
        if next == char1 {
            matched1
        } else if next == char2 {
            matched2
        } else {
            self.put_back_char();
            default
        }
    }

    fn read_comment(&mut self) {
        match self.next_char() {
            '\0' | '\r' | '\n' => return,
            '[' => match self.next_char() {
                '[' => loop {
                    if self.next_char() == ']' {
                        if self.next_char() == ']' {
                            return;
                        }
                    }
                },
                '=' => todo!("多行带等号注释"),
                _ => ()
            },
            _ => ()
        }
        loop {
            match self.next_char() {
                '\0' | '\r' | '\n' => return,
                _ => ()
            }
        };
    }

    pub fn next(&mut self) -> Token {
        let token = match self.next_char() {
            '\0' => Token::EoF,
            ' ' |  '\r' | '\n' | '\t' => self.next(),
            '-' => {
                match self.next_char() {
                    '-' => {
                        self.read_comment();
                        self.next()
                    },
                    _ => {
                        self.put_back_char();
                        Token::Sub
                    }
                }
            },
            ch => match ch {
                '+' => Token::Add,
                '*' => Token::Mul,
                '%' => Token::Mod,
                '^' => Token::Pow,
                '#' => Token::Len,
                '&' => Token::BitAnd,
                '|' => Token::BitOr,
                '(' => Token::ParL,
                ')' => Token::ParR,
                '{' => Token::CurlyL,
                '}' => Token::CurlyR,
                '[' => Token::SqurL,
                ']' => Token::SqurR,
                ';' => Token::SemiColon,
                ',' => Token::Comma,
                '/' => self.check_ahead(Token::Div, '/', Token::Idiv),
                '=' => self.check_ahead(Token::Assign, '=', Token::Equal),
                '~' => self.check_ahead(Token::BitXor, '=', Token::NotEq),
                ':' => self.check_ahead(Token::Colon, ':', Token::DoubColon),
                '<' => self.check_ahead2(Token::Less, '=', Token::LesEq, '<', Token::ShiftL),
                '>' => self.check_ahead2(Token::Greater, '=', Token::GreEq, '>', Token::ShiftR),
                '.' => match self.next_char() {
                    '.' => self.check_ahead(Token::Concat, '.', Token::Dots),
                    ch @ '0'..='9' => self.read_number(ch),
                    _ => {
                        self.put_back_char();
                        Token::Dot
                    }
                },
                ch@('"' | '\'') => self.read_string(ch),
                ch@'0'..='9' => self.read_number(ch),
                ch => self.read_name(ch)
            }
        };
        debug!("Token: {token}");
        token
    }
}

impl<T: Read + Seek> Iterator for Lex<T> {
    type Item = Token;
    fn next(&mut self) -> Option<Self::Item> {
        match self.next() {
            Token::EoF => None,
            t => Some(t)
        }
    }
}