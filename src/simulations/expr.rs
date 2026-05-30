//! A tiny symbolic math engine for one variable `t`: parse → differentiate →
//! simplify → render. It exists only to produce derivative *expression strings*
//! (velocity/acceleration/jerk) that are then compiled & evaluated by fasteval,
//! so there's a single evaluation path. Anything it can't parse falls back to
//! numeric differentiation at the call site.

use std::fmt::Write;

#[derive(Clone, Debug, PartialEq)]
pub enum Ast {
    Num(f64),
    Var,                  // the independent variable `t`
    Pi,
    E,
    Neg(Box<Ast>),
    Add(Box<Ast>, Box<Ast>),
    Sub(Box<Ast>, Box<Ast>),
    Mul(Box<Ast>, Box<Ast>),
    Div(Box<Ast>, Box<Ast>),
    Pow(Box<Ast>, Box<Ast>),
    Func(Func, Box<Ast>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Func {
    Sin,
    Cos,
    Tan,
    Sqrt,
    Exp,
    Ln,
}

impl Func {
    fn name(self) -> &'static str {
        match self {
            Func::Sin => "sin",
            Func::Cos => "cos",
            Func::Tan => "tan",
            Func::Sqrt => "sqrt",
            Func::Exp => "exp",
            Func::Ln => "ln",
        }
    }
}

// ─── Parser (recursive descent) ─────────────────────────────────────────────

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

pub fn parse(src: &str) -> Result<Ast, String> {
    let mut p = Parser { s: src.as_bytes(), i: 0 };
    let ast = p.expr()?;
    p.ws();
    if p.i != p.s.len() {
        return Err(format!("unexpected trailing input at byte {}", p.i));
    }
    Ok(ast)
}

impl<'a> Parser<'a> {
    fn ws(&mut self) {
        while self.i < self.s.len() && (self.s[self.i] as char).is_whitespace() {
            self.i += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.ws();
        self.s.get(self.i).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    // expr := term (('+'|'-') term)*
    fn expr(&mut self) -> Result<Ast, String> {
        let mut node = self.term()?;
        loop {
            match self.peek() {
                Some(b'+') => {
                    self.i += 1;
                    node = Ast::Add(Box::new(node), Box::new(self.term()?));
                }
                Some(b'-') => {
                    self.i += 1;
                    node = Ast::Sub(Box::new(node), Box::new(self.term()?));
                }
                _ => break,
            }
        }
        Ok(node)
    }

    // term := factor (('*'|'/') factor)*
    fn term(&mut self) -> Result<Ast, String> {
        let mut node = self.factor()?;
        loop {
            match self.peek() {
                Some(b'*') => {
                    self.i += 1;
                    node = Ast::Mul(Box::new(node), Box::new(self.factor()?));
                }
                Some(b'/') => {
                    self.i += 1;
                    node = Ast::Div(Box::new(node), Box::new(self.factor()?));
                }
                _ => break,
            }
        }
        Ok(node)
    }

    // factor := unary ('^' factor)?   (right-associative)
    fn factor(&mut self) -> Result<Ast, String> {
        let base = self.unary()?;
        if self.eat(b'^') {
            let exp = self.factor()?;
            Ok(Ast::Pow(Box::new(base), Box::new(exp)))
        } else {
            Ok(base)
        }
    }

    // unary := '-' unary | base
    fn unary(&mut self) -> Result<Ast, String> {
        if self.eat(b'-') {
            Ok(Ast::Neg(Box::new(self.unary()?)))
        } else {
            self.base()
        }
    }

    // base := number | ident | '(' expr ')'
    fn base(&mut self) -> Result<Ast, String> {
        match self.peek() {
            Some(b'(') => {
                self.i += 1;
                let e = self.expr()?;
                if !self.eat(b')') {
                    return Err("missing ')'".into());
                }
                Ok(e)
            }
            Some(c) if c.is_ascii_digit() || c == b'.' => self.number(),
            Some(c) if c.is_ascii_alphabetic() => self.ident(),
            other => Err(format!("unexpected token: {:?}", other.map(|c| c as char))),
        }
    }

    fn number(&mut self) -> Result<Ast, String> {
        self.ws();
        let start = self.i;
        while self.i < self.s.len()
            && (self.s[self.i].is_ascii_digit() || self.s[self.i] == b'.')
        {
            self.i += 1;
        }
        // optional exponent: 1e-3
        if self.i < self.s.len() && (self.s[self.i] == b'e' || self.s[self.i] == b'E') {
            // only consume as exponent if followed by digits/sign+digits
            let save = self.i;
            self.i += 1;
            if self.i < self.s.len() && (self.s[self.i] == b'+' || self.s[self.i] == b'-') {
                self.i += 1;
            }
            if self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
                while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
                    self.i += 1;
                }
            } else {
                self.i = save; // not an exponent (e.g. `e` constant)
            }
        }
        let text = std::str::from_utf8(&self.s[start..self.i]).unwrap();
        text.parse::<f64>()
            .map(Ast::Num)
            .map_err(|_| format!("bad number `{text}`"))
    }

    fn ident(&mut self) -> Result<Ast, String> {
        self.ws();
        let start = self.i;
        while self.i < self.s.len() && self.s[self.i].is_ascii_alphabetic() {
            self.i += 1;
        }
        let name = std::str::from_utf8(&self.s[start..self.i]).unwrap();
        let func = match name {
            "t" => return Ok(Ast::Var),
            "pi" => return Ok(Ast::Pi),
            "e" => return Ok(Ast::E),
            "sin" => Func::Sin,
            "cos" => Func::Cos,
            "tan" => Func::Tan,
            "sqrt" => Func::Sqrt,
            "exp" => Func::Exp,
            "ln" | "log" => Func::Ln,
            _ => return Err(format!("unsupported identifier `{name}`")),
        };
        // function call: name '(' expr ')'   (also accept `pi()`/`e()` handled above only as consts)
        if !self.eat(b'(') {
            return Err(format!("`{name}` must be called like {name}(...)"));
        }
        let arg = self.expr()?;
        if !self.eat(b')') {
            return Err("missing ')' after function argument".into());
        }
        Ok(Ast::Func(func, Box::new(arg)))
    }
}

// ─── Differentiation (d/dt) ─────────────────────────────────────────────────

fn boxed(a: Ast) -> Box<Ast> {
    Box::new(a)
}

pub fn diff(a: &Ast) -> Ast {
    match a {
        Ast::Num(_) | Ast::Pi | Ast::E => Ast::Num(0.0),
        Ast::Var => Ast::Num(1.0),
        Ast::Neg(u) => Ast::Neg(boxed(diff(u))),
        Ast::Add(u, v) => Ast::Add(boxed(diff(u)), boxed(diff(v))),
        Ast::Sub(u, v) => Ast::Sub(boxed(diff(u)), boxed(diff(v))),
        // (uv)' = u'v + uv'
        Ast::Mul(u, v) => Ast::Add(
            boxed(Ast::Mul(boxed(diff(u)), v.clone())),
            boxed(Ast::Mul(u.clone(), boxed(diff(v)))),
        ),
        // (u/v)' = (u'v - uv') / v^2
        Ast::Div(u, v) => Ast::Div(
            boxed(Ast::Sub(
                boxed(Ast::Mul(boxed(diff(u)), v.clone())),
                boxed(Ast::Mul(u.clone(), boxed(diff(v)))),
            )),
            boxed(Ast::Pow(v.clone(), boxed(Ast::Num(2.0)))),
        ),
        // Only support constant exponents: (u^n)' = n*u^(n-1)*u'
        Ast::Pow(u, n) => {
            if let Some(c) = as_const(n) {
                let inner = Ast::Mul(
                    boxed(Ast::Num(c)),
                    boxed(Ast::Pow(u.clone(), boxed(Ast::Num(c - 1.0)))),
                );
                Ast::Mul(boxed(inner), boxed(diff(u)))
            } else {
                // not differentiable by this engine
                Ast::Func(Func::Ln, boxed(Ast::Num(f64::NAN))) // sentinel -> caught by simplify? No:
            }
        }
        Ast::Func(f, u) => {
            let outer = match f {
                Func::Sin => Ast::Func(Func::Cos, u.clone()),
                Func::Cos => Ast::Neg(boxed(Ast::Func(Func::Sin, u.clone()))),
                Func::Tan => Ast::Div(
                    boxed(Ast::Num(1.0)),
                    boxed(Ast::Pow(boxed(Ast::Func(Func::Cos, u.clone())), boxed(Ast::Num(2.0)))),
                ),
                Func::Sqrt => Ast::Div(
                    boxed(Ast::Num(1.0)),
                    boxed(Ast::Mul(boxed(Ast::Num(2.0)), boxed(Ast::Func(Func::Sqrt, u.clone())))),
                ),
                Func::Exp => Ast::Func(Func::Exp, u.clone()),
                Func::Ln => Ast::Div(boxed(Ast::Num(1.0)), u.clone()),
            };
            Ast::Mul(boxed(outer), boxed(diff(u)))
        }
    }
}

/// If the node is a constant (number/pi/e or constant arithmetic), return its value.
fn as_const(a: &Ast) -> Option<f64> {
    match a {
        Ast::Num(n) => Some(*n),
        Ast::Pi => Some(std::f64::consts::PI),
        Ast::E => Some(std::f64::consts::E),
        Ast::Neg(u) => Some(-as_const(u)?),
        Ast::Add(u, v) => Some(as_const(u)? + as_const(v)?),
        Ast::Sub(u, v) => Some(as_const(u)? - as_const(v)?),
        Ast::Mul(u, v) => Some(as_const(u)? * as_const(v)?),
        Ast::Div(u, v) => Some(as_const(u)? / as_const(v)?),
        Ast::Pow(u, v) => Some(as_const(u)?.powf(as_const(v)?)),
        Ast::Func(_, _) | Ast::Var => None,
    }
}

/// Did differentiation produce the NaN sentinel (unsupported, e.g. t^t)?
fn has_nan(a: &Ast) -> bool {
    match a {
        Ast::Num(n) => n.is_nan(),
        Ast::Var | Ast::Pi | Ast::E => false,
        Ast::Neg(u) | Ast::Func(_, u) => has_nan(u),
        Ast::Add(u, v) | Ast::Sub(u, v) | Ast::Mul(u, v) | Ast::Div(u, v) | Ast::Pow(u, v) => {
            has_nan(u) || has_nan(v)
        }
    }
}

// ─── Simplification (light) ─────────────────────────────────────────────────

pub fn simplify(a: Ast) -> Ast {
    // Fold any fully-constant subtree to a number.
    if let Some(c) = as_const(&a) {
        if c.is_finite() {
            return Ast::Num(c);
        }
    }
    match a {
        Ast::Neg(u) => {
            let u = simplify(*u);
            match u {
                Ast::Num(n) => Ast::Num(-n),
                other => Ast::Neg(boxed(other)),
            }
        }
        Ast::Add(u, v) => {
            let (u, v) = (simplify(*u), simplify(*v));
            match (&u, &v) {
                (Ast::Num(n), _) if *n == 0.0 => v,
                (_, Ast::Num(n)) if *n == 0.0 => u,
                _ => Ast::Add(boxed(u), boxed(v)),
            }
        }
        Ast::Sub(u, v) => {
            let u = simplify(*u);
            let v = simplify(*v);
            if matches!(v, Ast::Num(n) if n == 0.0) {
                return u;
            }
            // 0 - v  ->  -v  (folded into a coefficient where possible)
            if matches!(u, Ast::Num(n) if n == 0.0) {
                return simplify(Ast::Mul(boxed(Ast::Num(-1.0)), boxed(v)));
            }
            Ast::Sub(boxed(u), boxed(v))
        }
        Ast::Mul(u, v) => {
            let (u, v) = (simplify(*u), simplify(*v));
            match (&u, &v) {
                (Ast::Num(n), _) if *n == 0.0 => Ast::Num(0.0),
                (_, Ast::Num(n)) if *n == 0.0 => Ast::Num(0.0),
                (Ast::Num(n), _) if *n == 1.0 => v,
                (_, Ast::Num(n)) if *n == 1.0 => u,
                // Pull a constant into a nested constant factor: a*(b*x) -> (a*b)*x.
                (Ast::Num(a), Ast::Mul(b, c)) if as_const(b).is_some() => {
                    simplify(Ast::Mul(boxed(Ast::Num(a * as_const(b).unwrap())), c.clone()))
                }
                (Ast::Num(a), Ast::Mul(b, c)) if as_const(c).is_some() => {
                    simplify(Ast::Mul(boxed(Ast::Num(a * as_const(c).unwrap())), b.clone()))
                }
                (Ast::Mul(b, c), Ast::Num(a)) if as_const(b).is_some() => {
                    simplify(Ast::Mul(boxed(Ast::Num(a * as_const(b).unwrap())), c.clone()))
                }
                (Ast::Mul(b, c), Ast::Num(a)) if as_const(c).is_some() => {
                    simplify(Ast::Mul(boxed(Ast::Num(a * as_const(c).unwrap())), b.clone()))
                }
                // -1 * x  ->  -x  (only once constant-pulling above didn't apply)
                (Ast::Num(n), _) if *n == -1.0 => Ast::Neg(boxed(v)),
                _ => Ast::Mul(boxed(u), boxed(v)),
            }
        }
        Ast::Div(u, v) => {
            let (u, v) = (simplify(*u), simplify(*v));
            match (&u, &v) {
                (Ast::Num(n), _) if *n == 0.0 => Ast::Num(0.0),
                (_, Ast::Num(n)) if *n == 1.0 => u,
                _ => Ast::Div(boxed(u), boxed(v)),
            }
        }
        Ast::Pow(u, v) => {
            let (u, v) = (simplify(*u), simplify(*v));
            match &v {
                Ast::Num(n) if *n == 1.0 => u,
                Ast::Num(n) if *n == 0.0 => Ast::Num(1.0),
                _ => Ast::Pow(boxed(u), boxed(v)),
            }
        }
        Ast::Func(f, u) => Ast::Func(f, boxed(simplify(*u))),
        leaf => leaf,
    }
}

// ─── Rendering (fasteval-compatible) ────────────────────────────────────────

fn fmt_num(n: f64) -> String {
    if n == n.trunc() && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        // trim to a reasonable precision
        let s = format!("{n:.4}");
        let s = s.trim_end_matches('0').trim_end_matches('.');
        s.to_string()
    }
}

/// Precedence: higher binds tighter. add/sub=1, mul/div=2, unary=3, pow=4, atom=5.
fn prec(a: &Ast) -> u8 {
    match a {
        Ast::Add(..) | Ast::Sub(..) => 1,
        Ast::Mul(..) | Ast::Div(..) => 2,
        Ast::Neg(..) => 3,
        Ast::Pow(..) => 4,
        _ => 5,
    }
}

pub fn to_string(a: &Ast) -> String {
    let mut s = String::new();
    write_node(&mut s, a, 0);
    s
}

fn write_child(out: &mut String, child: &Ast, parent_prec: u8) {
    if prec(child) < parent_prec {
        out.push('(');
        write_node(out, child, 0);
        out.push(')');
    } else {
        write_node(out, child, parent_prec);
    }
}

fn write_node(out: &mut String, a: &Ast, parent_prec: u8) {
    match a {
        Ast::Num(n) => out.push_str(&fmt_num(*n)),
        Ast::Var => out.push('t'),
        Ast::Pi => out.push_str("pi()"),
        Ast::E => out.push_str("e()"),
        Ast::Neg(u) => {
            out.push('-');
            write_child(out, u, 3);
        }
        Ast::Add(u, v) => {
            write_child(out, u, 1);
            out.push_str(" + ");
            write_child(out, v, 1);
        }
        Ast::Sub(u, v) => {
            write_child(out, u, 1);
            out.push_str(" - ");
            write_child(out, v, 2); // right side of subtraction needs tighter binding
        }
        Ast::Mul(u, v) => {
            write_child(out, u, 2);
            out.push('*');
            write_child(out, v, 2);
        }
        Ast::Div(u, v) => {
            write_child(out, u, 2);
            out.push('/');
            write_child(out, v, 3);
        }
        Ast::Pow(u, v) => {
            write_child(out, u, 5);
            out.push('^');
            write_child(out, v, 4);
        }
        Ast::Func(f, u) => {
            let _ = write!(out, "{}(", f.name());
            write_node(out, u, 0);
            out.push(')');
        }
    }
    let _ = parent_prec;
}

/// Parse, differentiate `n` times, simplify, and render — all or nothing.
/// Returns `None` if the expression isn't supported or yields an unsupported
/// derivative (caller should fall back to numeric differentiation).
pub fn nth_derivative_str(src: &str, n: u32) -> Option<String> {
    let mut ast = parse(src).ok()?;
    for _ in 0..n {
        ast = simplify(diff(&ast));
        if has_nan(&ast) {
            return None;
        }
    }
    Some(to_string(&ast))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(src: &str) -> String {
        nth_derivative_str(src, 1).unwrap()
    }

    #[test]
    fn polynomial() {
        assert_eq!(d("14.142*t - 4.9*t^2"), "14.142 - 9.8*t");
        assert_eq!(d("30 - 4.9*t^2"), "-9.8*t");
        assert_eq!(d("15*t"), "15");
        assert_eq!(d("8*t + 5"), "8");
    }

    #[test]
    fn second_and_third() {
        assert_eq!(nth_derivative_str("4.9*t^2", 2).unwrap(), "9.8");
        assert_eq!(nth_derivative_str("4.9*t^2", 3).unwrap(), "0");
    }

    #[test]
    fn trig_and_chain() {
        assert_eq!(d("sin(t)"), "cos(t)");
        assert_eq!(d("cos(t)"), "-sin(t)");
        // d/dt sin(2*t) = cos(2*t)*2
        assert_eq!(d("sin(2*t)"), "cos(2*t)*2");
    }

    #[test]
    fn unsupported_returns_none() {
        assert!(parse("abs(t)").is_err());
        assert!(nth_derivative_str("t^t", 1).is_none());
    }

    #[test]
    fn roundtrips_through_fasteval() {
        // The rendered derivative must be valid fasteval syntax.
        let s = d("14.142*t - 4.9*t^2");
        let parser = fasteval::Parser::new();
        let mut slab = fasteval::Slab::new();
        assert!(parser.parse(&s, &mut slab.ps).is_ok(), "fasteval rejected `{s}`");
    }
}
