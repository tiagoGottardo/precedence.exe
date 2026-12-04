use core::panic;
use std::str::Chars;

struct Lexer<'a> {
    chars: Chars<'a>,
}

#[derive(Debug)]
enum Op {
    Add,
    Subtract,
    Multiply,
    Division,
    Power,
}

enum Associativity {
    Left,
    Right,
}

impl Op {
    fn precedence(&self) -> u8 {
        match self {
            Self::Add | Self::Subtract => 0,
            Self::Multiply | Self::Division => 1,
            Self::Power => 2,
        }
    }

    fn associativity(&self) -> Associativity {
        match self {
            Self::Power => Associativity::Right,
            _ => Associativity::Left,
        }
    }
}

#[derive(Debug)]
enum Token {
    Literal(i32),
    Operator(Op),
}

const EOF: char = '\0';

impl<'a> Lexer<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            chars: input.chars(),
        }
    }

    fn first(&self) -> char {
        self.chars.clone().next().unwrap_or(EOF)
    }

    fn advance_token(&mut self) -> Option<Token> {
        Some(match self.first() {
            '0'..'9' => Token::Literal(self.parse_number()),
            '+' | '-' | '*' | '/' | '^' => Token::Operator(self.parse_op()),
            ' ' | '\n' => {
                self.chars.next();
                self.advance_token()?
            }
            EOF => return None,
            _ => panic!("Some shit happenned!"),
        })
    }

    fn gen_tokens(mut self: Self) -> Vec<Token> {
        let mut tokens = Vec::new();
        while let Some(token) = self.advance_token() {
            tokens.push(token);
        }
        tokens
    }

    fn parse_op(&mut self) -> Op {
        match self.chars.next() {
            Some('+') => Op::Add,
            Some('-') => Op::Subtract,
            Some('*') => Op::Multiply,
            Some('/') => Op::Division,
            Some('^') => Op::Power,
            _ => panic!(),
        }
    }

    fn parse_number(&mut self) -> i32 {
        let mut result = String::new();

        loop {
            match self.first() {
                ' ' | '\n' | '\0' => break,
                '0'..'9' => result.push(self.chars.next().unwrap()),
                _ => panic!(),
            }
        }

        result.parse::<i32>().expect("It should be a valid number!")
    }
}

fn main() {
    let input = "1 + 3 * 5 - 3 ^ 2";

    let tokens = Lexer::gen_tokens(Lexer::new(input));

    tokens.iter().for_each(|t| println!("{:?}", t));

    let node = Parser::new(tokens).parse_expr(0);

    dbg!(&node);

    println!("{} = {}", input, node.eval());
}

struct Parser {
    tokens: Vec<Token>,
}

#[derive(Debug)]
struct Node {
    token: Token,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens }
    }

    fn next(&mut self) -> Option<Token> {
        if self.tokens.is_empty() {
            None
        } else {
            Some(self.tokens.remove(0))
        }
    }

    fn parse_expr(&mut self, allowed_prec: u8) -> Node {
        let mut left = if let Some(token @ Token::Literal(_)) = self.next() {
            Node {
                token,
                left: None,
                right: None,
            }
        } else {
            panic!();
        };

        while let Some(Token::Operator(op)) = self.tokens.first()
            && op.precedence() >= allowed_prec
            && let Some(Token::Operator(op)) = self.next()
        {
            let next_allowed_prec = if let Associativity::Left = op.associativity() {
                op.precedence() + 1
            } else {
                op.precedence()
            };

            let right = self.parse_expr(next_allowed_prec);

            left = Node {
                token: Token::Operator(op),
                left: Some(Box::new(left)),
                right: Some(Box::new(right)),
            }
        }

        left
    }
}

impl Node {
    fn eval(&self) -> i32 {
        match (&self.token, &self.left, &self.right) {
            (Token::Literal(number), None, None) => *number,
            (Token::Operator(Op::Add), Some(left), Some(right)) => left.eval() + right.eval(),
            (Token::Operator(Op::Subtract), Some(left), Some(right)) => left.eval() - right.eval(),
            (Token::Operator(Op::Multiply), Some(left), Some(right)) => left.eval() * right.eval(),
            (Token::Operator(Op::Division), Some(left), Some(right)) => left.eval() / right.eval(),
            (Token::Operator(Op::Power), Some(left), Some(right)) => {
                left.eval().pow(right.eval() as u32)
            }
            _ => panic!(),
        }
    }
}
