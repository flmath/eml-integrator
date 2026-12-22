use std::fmt;
use crate::num::{BigInt, BigRat, Complex64};

/// High-level symbolic AST supporting Mathematica, SymPy, and EML expressions.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Expr {
    Rat(BigRat),
    ConstE,
    ConstPi,
    ConstI,
    Var, // default integration variable x
    Neg(Box<Expr>),
    Add(Vec<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Vec<Expr>),
    Div(Box<Expr>, Box<Expr>),
    Pow(Box<Expr>, Box<Expr>),
    Exp(Box<Expr>),
    Ln(Box<Expr>),
    Sin(Box<Expr>),
    Cos(Box<Expr>),
    Tan(Box<Expr>),
    Sinh(Box<Expr>),
    Cosh(Box<Expr>),
    Tanh(Box<Expr>),
    Asin(Box<Expr>),
    Acos(Box<Expr>),
    Atan(Box<Expr>),
    Sqrt(Box<Expr>),
    Eml(Box<Expr>, Box<Expr>),
}

impl Expr {
    pub fn zero() -> Self {
        Self::Rat(BigRat::zero())
    }

    pub fn one() -> Self {
        Self::Rat(BigRat::one())
    }

    pub fn int(n: i64) -> Self {
        Self::Rat(BigRat::from_i64(n))
    }

    pub fn rat(p: i64, q: i64) -> Self {
        Self::Rat(BigRat::new_i64(p, q))
    }

    pub fn is_zero(&self) -> bool {
        matches!(self, Expr::Rat(r) if r.is_zero())
    }

    pub fn is_one(&self) -> bool {
        matches!(self, Expr::Rat(r) if r.is_one())
    }

    pub fn neg(a: Expr) -> Self {
        match a {
            Expr::Rat(r) => Expr::Rat(-r),
            Expr::Neg(inner) => *inner,
            other => Expr::Neg(Box::new(other)),
        }
    }

    pub fn add(a: Expr, b: Expr) -> Self {
        if a.is_zero() {
            return b;
        }
        if b.is_zero() {
            return a;
        }
        if let (Expr::Rat(ra), Expr::Rat(rb)) = (&a, &b) {
            return Expr::Rat(ra + rb);
        }
        let mut terms = Vec::new();
        match a {
            Expr::Add(v) => terms.extend(v),
            other => terms.push(other),
        }
        match b {
            Expr::Add(v) => terms.extend(v),
            other => terms.push(other),
        }
        Expr::Add(terms)
    }

    pub fn sub(a: Expr, b: Expr) -> Self {
        if b.is_zero() {
            return a;
        }
        if a.is_zero() {
            return Self::neg(b);
        }
        if a == b {
            return Self::zero();
        }
        if let (Expr::Rat(ra), Expr::Rat(rb)) = (&a, &b) {
            return Expr::Rat(ra - rb);
        }
        Expr::Sub(Box::new(a), Box::new(b))
    }

    pub fn mul(a: Expr, b: Expr) -> Self {
        if a.is_zero() || b.is_zero() {
            return Self::zero();
        }
        if a.is_one() {
            return b;
        }
        if b.is_one() {
            return a;
        }
        if let Expr::Rat(r) = &a {
            if r.is_neg_one() {
                return Self::neg(b);
            }
        }
        if let Expr::Rat(r) = &b {
            if r.is_neg_one() {
                return Self::neg(a);
            }
        }
        if let (Expr::Rat(ra), Expr::Rat(rb)) = (&a, &b) {
            return Expr::Rat(ra * rb);
        }
        let mut factors = Vec::new();
        match a {
            Expr::Mul(v) => factors.extend(v),
            other => factors.push(other),
        }
        match b {
            Expr::Mul(v) => factors.extend(v),
            other => factors.push(other),
        }
        Expr::Mul(factors)
    }

    pub fn div(a: Expr, b: Expr) -> Self {
        if a.is_zero() {
            return Self::zero();
        }
        if b.is_one() {
            return a;
        }
        if a == b {
            return Self::one();
        }
        if let (Expr::Rat(ra), Expr::Rat(rb)) = (&a, &b) {
            if !rb.is_zero() {
                return Expr::Rat(ra / rb);
            }
        }
        Expr::Div(Box::new(a), Box::new(b))
    }

    pub fn pow(a: Expr, b: Expr) -> Self {
        if b.is_zero() {
            return Self::one();
        }
        if b.is_one() {
            return a;
        }
        if a.is_one() {
            return Self::one();
        }
        if a == Expr::ConstE {
            return Self::exp(b);
        }
        if let (Expr::Rat(ra), Expr::Rat(rb)) = (&a, &b) {
            if let Some(exp_i) = rb.to_i64() {
                if (-64..=64).contains(&exp_i) && (!ra.is_zero() || exp_i > 0) {
                    return Expr::Rat(ra.pow_i32(exp_i as i32));
                }
            }
        }
        Expr::Pow(Box::new(a), Box::new(b))
    }

    pub fn exp(a: Expr) -> Self {
        if a.is_zero() {
            return Self::one();
        }
        if a.is_one() {
            return Expr::ConstE;
        }
        if let Expr::Ln(inner) = a {
            return *inner;
        }
        Expr::Exp(Box::new(a))
    }

    pub fn ln(a: Expr) -> Self {
        if a.is_one() {
            return Self::zero();
        }
        if a == Expr::ConstE {
            return Self::one();
        }
        Expr::Ln(Box::new(a))
    }

    /// Lower trigonometric, hyperbolic, inverse-trig, sqrt, and general powers into pure exp-log + rational arithmetic.
    pub fn lower_to_explog(&self) -> Expr {
        match self {
            Expr::Rat(_) | Expr::ConstE | Expr::ConstPi | Expr::ConstI | Expr::Var => self.clone(),
            Expr::Neg(a) => Expr::neg(a.lower_to_explog()),
            Expr::Add(v) => {
                let mut acc = Expr::zero();
                for t in v {
                    acc = Expr::add(acc, t.lower_to_explog());
                }
                acc
            }
            Expr::Sub(a, b) => Expr::sub(a.lower_to_explog(), b.lower_to_explog()),
            Expr::Mul(v) => {
                let mut acc = Expr::one();
                for f in v {
                    acc = Expr::mul(acc, f.lower_to_explog());
                }
                acc
            }
            Expr::Div(a, b) => Expr::div(a.lower_to_explog(), b.lower_to_explog()),
            Expr::Exp(a) => Expr::exp(a.lower_to_explog()),
            Expr::Ln(a) => Expr::ln(a.lower_to_explog()),
            Expr::Eml(a, b) => Expr::sub(Expr::exp(a.lower_to_explog()), Expr::ln(b.lower_to_explog())),
            Expr::Sqrt(a) => {
                let u = a.lower_to_explog();
                Expr::Pow(Box::new(u), Box::new(Expr::rat(1, 2)))
            }
            Expr::Pow(a, b) => {
                let la = a.lower_to_explog();
                let lb = b.lower_to_explog();
                if la == Expr::ConstE {
                    return Expr::exp(lb);
                }
                if let Expr::Rat(r) = &lb {
                    if r.is_integer() {
                        return Expr::pow(la, lb);
                    }
                    // Keep rational exponent Pow(u, p/q) explicit for Risch radical check
                    return Expr::Pow(Box::new(la), Box::new(lb));
                }
                Expr::exp(Expr::mul(lb, Expr::ln(la)))
            }
            Expr::Sin(a) => {
                // (exp(i*u) - exp(-i*u)) / (2*i)
                let u = a.lower_to_explog();
                let iu = Expr::mul(Expr::ConstI, u);
                let e_pos = Expr::exp(iu.clone());
                let e_neg = Expr::exp(Expr::neg(iu));
                Expr::div(Expr::sub(e_pos, e_neg), Expr::mul(Expr::int(2), Expr::ConstI))
            }
            Expr::Cos(a) => {
                // (exp(i*u) + exp(-i*u)) / 2
                let u = a.lower_to_explog();
                let iu = Expr::mul(Expr::ConstI, u);
                let e_pos = Expr::exp(iu.clone());
                let e_neg = Expr::exp(Expr::neg(iu));
                Expr::div(Expr::add(e_pos, e_neg), Expr::int(2))
            }
            Expr::Tan(a) => {
                Expr::div(Expr::Sin(a.clone()).lower_to_explog(), Expr::Cos(a.clone()).lower_to_explog())
            }
            Expr::Sinh(a) => {
                let u = a.lower_to_explog();
                Expr::div(Expr::sub(Expr::exp(u.clone()), Expr::exp(Expr::neg(u))), Expr::int(2))
            }
            Expr::Cosh(a) => {
                let u = a.lower_to_explog();
                Expr::div(Expr::add(Expr::exp(u.clone()), Expr::exp(Expr::neg(u))), Expr::int(2))
            }
            Expr::Tanh(a) => {
                Expr::div(Expr::Sinh(a.clone()).lower_to_explog(), Expr::Cosh(a.clone()).lower_to_explog())
            }
            Expr::Atan(a) => {
                // (1 / (2*i)) * ln((1 + i*u) / (1 - i*u))
                let u = a.lower_to_explog();
                let iu = Expr::mul(Expr::ConstI, u);
                let num = Expr::add(Expr::one(), iu.clone());
                let den = Expr::sub(Expr::one(), iu);
                Expr::div(Expr::ln(Expr::div(num, den)), Expr::mul(Expr::int(2), Expr::ConstI))
            }
            Expr::Asin(a) => {
                // -i * ln(i*u + sqrt(1 - u^2))
                let u = a.lower_to_explog();
                let iu = Expr::mul(Expr::ConstI, u.clone());
                let rad = Expr::Pow(
                    Box::new(Expr::sub(Expr::one(), Expr::pow(u, Expr::int(2)))),
                    Box::new(Expr::rat(1, 2)),
                );
                Expr::mul(Expr::neg(Expr::ConstI), Expr::ln(Expr::add(iu, rad)))
            }
            Expr::Acos(a) => {
                // pi/2 - asin(u)
                Expr::sub(Expr::div(Expr::ConstPi, Expr::int(2)), Expr::Asin(a.clone()).lower_to_explog())
            }
        }
    }

    /// Exact symbolic differentiation with respect to x.
    pub fn diff(&self) -> Expr {
        match self {
            Expr::Rat(_) | Expr::ConstE | Expr::ConstPi | Expr::ConstI => Expr::zero(),
            Expr::Var => Expr::one(),
            Expr::Neg(a) => Expr::neg(a.diff()),
            Expr::Add(v) => {
                let mut acc = Expr::zero();
                for t in v {
                    acc = Expr::add(acc, t.diff());
                }
                acc
            }
            Expr::Sub(a, b) => Expr::sub(a.diff(), b.diff()),
            Expr::Mul(v) => {
                let mut sum = Expr::zero();
                for i in 0..v.len() {
                    let di = v[i].diff();
                    if di.is_zero() {
                        continue;
                    }
                    let mut prod = di;
                    for (j, factor) in v.iter().enumerate() {
                        if i != j {
                            prod = Expr::mul(prod, factor.clone());
                        }
                    }
                    sum = Expr::add(sum, prod);
                }
                sum
            }
            Expr::Div(a, b) => {
                let num = Expr::sub(Expr::mul(a.diff(), (**b).clone()), Expr::mul((**a).clone(), b.diff()));
                let den = Expr::pow((**b).clone(), Expr::int(2));
                Expr::div(num, den)
            }
            Expr::Pow(a, b) => {
                if let Expr::Rat(r) = &**b {
                    let coeff = Expr::Rat(r.clone());
                    let exp_m1 = Expr::Rat(r - &BigRat::one());
                    return Expr::mul(Expr::mul(coeff, Expr::pow((**a).clone(), exp_m1)), a.diff());
                }
                // d/dx(a^b) = a^b * (b' * ln(a) + b * a' / a)
                let term1 = Expr::mul(b.diff(), Expr::ln((**a).clone()));
                let term2 = Expr::div(Expr::mul((**b).clone(), a.diff()), (**a).clone());
                Expr::mul(self.clone(), Expr::add(term1, term2))
            }
            Expr::Exp(a) => Expr::mul(a.diff(), self.clone()),
            Expr::Ln(a) => Expr::div(a.diff(), (**a).clone()),
            Expr::Sin(a) => Expr::mul(a.diff(), Expr::Cos(a.clone())),
            Expr::Cos(a) => Expr::neg(Expr::mul(a.diff(), Expr::Sin(a.clone()))),
            Expr::Tan(a) => Expr::div(a.diff(), Expr::pow(Expr::Cos(a.clone()), Expr::int(2))),
            Expr::Sinh(a) => Expr::mul(a.diff(), Expr::Cosh(a.clone())),
            Expr::Cosh(a) => Expr::mul(a.diff(), Expr::Sinh(a.clone())),
            Expr::Tanh(a) => Expr::div(a.diff(), Expr::pow(Expr::Cosh(a.clone()), Expr::int(2))),
            Expr::Sqrt(a) => Expr::div(a.diff(), Expr::mul(Expr::int(2), self.clone())),
            Expr::Atan(a) => Expr::div(a.diff(), Expr::add(Expr::one(), Expr::pow((**a).clone(), Expr::int(2)))),
            Expr::Asin(a) => Expr::div(a.diff(), Expr::Sqrt(Box::new(Expr::sub(Expr::one(), Expr::pow((**a).clone(), Expr::int(2)))))),
            Expr::Acos(a) => Expr::neg(Expr::div(a.diff(), Expr::Sqrt(Box::new(Expr::sub(Expr::one(), Expr::pow((**a).clone(), Expr::int(2))))))),
            Expr::Eml(l, r) => Expr::sub(Expr::mul(l.diff(), Expr::exp((**l).clone())), Expr::div(r.diff(), (**r).clone())),
        }
    }

    pub fn eval_complex(&self, z: Complex64) -> Option<Complex64> {
        match self {
            Expr::Rat(r) => Some(Complex64::new(r.to_f64(), 0.0)),
            Expr::ConstE => Some(Complex64::new(std::f64::consts::E, 0.0)),
            Expr::ConstPi => Some(Complex64::new(std::f64::consts::PI, 0.0)),
            Expr::ConstI => Some(Complex64::new(0.0, 1.0)),
            Expr::Var => Some(z),
            Expr::Neg(a) => {
                let v = a.eval_complex(z)?;
                Some(Complex64::new(-v.re, -v.im))
            }
            Expr::Add(v) => {
                let mut acc = Complex64::new(0.0, 0.0);
                for t in v {
                    acc = acc.add(t.eval_complex(z)?);
                }
                Some(acc)
            }
            Expr::Sub(a, b) => Some(a.eval_complex(z)?.sub(b.eval_complex(z)?)),
            Expr::Mul(v) => {
                let mut acc = Complex64::new(1.0, 0.0);
                for f in v {
                    acc = acc.mul(f.eval_complex(z)?);
                }
                Some(acc)
            }
            Expr::Div(a, b) => a.eval_complex(z)?.div(b.eval_complex(z)?),
            Expr::Pow(a, b) => {
                let base = a.eval_complex(z)?;
                if let Expr::Rat(r) = &**b {
                    if let Some(ei) = r.to_i64() {
                        if (-32..=32).contains(&ei) {
                            let mut acc = Complex64::new(1.0, 0.0);
                            let mut bcur = if ei >= 0 { base } else { Complex64::new(1.0, 0.0).div(base)? };
                            let mut e = ei.unsigned_abs();
                            while e > 0 {
                                if e & 1 == 1 {
                                    acc = acc.mul(bcur);
                                }
                                e >>= 1;
                                if e > 0 {
                                    bcur = bcur.mul(bcur);
                                }
                            }
                            return acc.is_finite().then_some(acc);
                        }
                    }
                }
                base.pow(b.eval_complex(z)?)
            }
            Expr::Exp(a) => a.eval_complex(z)?.exp(),
            Expr::Ln(a) => a.eval_complex(z)?.ln(),
            Expr::Sqrt(a) => a.eval_complex(z)?.pow(Complex64::new(0.5, 0.0)),
            Expr::Eml(l, r) => l.eval_complex(z)?.eml(r.eval_complex(z)?),
            other => other.lower_to_explog().eval_complex(z),
        }
    }

    fn prec(&self) -> u8 {
        match self {
            Expr::Add(_) | Expr::Sub(_, _) => 1,
            Expr::Rat(r) if !r.is_integer() => 2,
            Expr::Mul(_) | Expr::Div(_, _) => 2,
            Expr::Rat(r) if r.is_neg() => 3,
            Expr::Neg(_) => 3,
            Expr::Pow(_, _) => 4,
            _ => 5,
        }
    }

    /// Render expression in valid SymPy syntax.
    pub fn to_sympy(&self) -> String {
        self.fmt_sympy(0)
    }

    fn fmt_sympy(&self, parent_prec: u8) -> String {
        let p = self.prec();
        let s = match self {
            Expr::Rat(r) => {
                if r.den().is_one() {
                    r.num().to_string()
                } else {
                    format!("{}/{}", r.num(), r.den())
                }
            }
            Expr::ConstE => "E".to_string(),
            Expr::ConstPi => "pi".to_string(),
            Expr::ConstI => "I".to_string(),
            Expr::Var => "x".to_string(),
            Expr::Neg(a) => format!("-{}", a.fmt_sympy(3)),
            Expr::Add(v) => {
                if v.is_empty() {
                    "0".to_string()
                } else {
                    let mut out = v[0].fmt_sympy(1);
                    for term in &v[1..] {
                        if let Expr::Neg(inner) = term {
                            out.push_str(&format!(" - {}", inner.fmt_sympy(2)));
                        } else if let Expr::Rat(r) = term {
                            if r.is_neg() {
                                out.push_str(&format!(" - {}", (-r).to_string()));
                                continue;
                            }
                            out.push_str(&format!(" + {}", term.fmt_sympy(1)));
                        } else {
                            out.push_str(&format!(" + {}", term.fmt_sympy(1)));
                        }
                    }
                    out
                }
            }
            Expr::Sub(a, b) => format!("{} - {}", a.fmt_sympy(1), b.fmt_sympy(2)),
            Expr::Mul(v) => {
                if v.is_empty() {
                    "1".to_string()
                } else {
                    v.iter().map(|f| f.fmt_sympy(2)).collect::<Vec<_>>().join("*")
                }
            }
            Expr::Div(a, b) => format!("{}/{}", a.fmt_sympy(2), b.fmt_sympy(3)),
            Expr::Pow(a, b) => format!("{}**{}", a.fmt_sympy(5), b.fmt_sympy(4)),
            Expr::Exp(a) => format!("exp({})", a.fmt_sympy(0)),
            Expr::Ln(a) => format!("log({})", a.fmt_sympy(0)),
            Expr::Sin(a) => format!("sin({})", a.fmt_sympy(0)),
            Expr::Cos(a) => format!("cos({})", a.fmt_sympy(0)),
            Expr::Tan(a) => format!("tan({})", a.fmt_sympy(0)),
            Expr::Sinh(a) => format!("sinh({})", a.fmt_sympy(0)),
            Expr::Cosh(a) => format!("cosh({})", a.fmt_sympy(0)),
            Expr::Tanh(a) => format!("tanh({})", a.fmt_sympy(0)),
            Expr::Asin(a) => format!("asin({})", a.fmt_sympy(0)),
            Expr::Acos(a) => format!("acos({})", a.fmt_sympy(0)),
            Expr::Atan(a) => format!("atan({})", a.fmt_sympy(0)),
            Expr::Sqrt(a) => format!("sqrt({})", a.fmt_sympy(0)),
            Expr::Eml(l, r) => format!("eml({}, {})", l.fmt_sympy(0), r.fmt_sympy(0)),
        };
        if p < parent_prec {
            format!("({})", s)
        } else {
            s
        }
    }

    /// Render expression in valid Mathematica InputForm.
    pub fn to_mathematica(&self) -> String {
        self.fmt_mma(0)
    }

    fn fmt_mma(&self, parent_prec: u8) -> String {
        let p = self.prec();
        let s = match self {
            Expr::Rat(r) => {
                if r.den().is_one() {
                    r.num().to_string()
                } else {
                    format!("{}/{}", r.num(), r.den())
                }
            }
            Expr::ConstE => "E".to_string(),
            Expr::ConstPi => "Pi".to_string(),
            Expr::ConstI => "I".to_string(),
            Expr::Var => "x".to_string(),
            Expr::Neg(a) => format!("-{}", a.fmt_mma(3)),
            Expr::Add(v) => {
                if v.is_empty() {
                    "0".to_string()
                } else {
                    let mut out = v[0].fmt_mma(1);
                    for term in &v[1..] {
                        if let Expr::Neg(inner) = term {
                            out.push_str(&format!(" - {}", inner.fmt_mma(2)));
                        } else if let Expr::Rat(r) = term {
                            if r.is_neg() {
                                out.push_str(&format!(" - {}", (-r).to_string()));
                                continue;
                            }
                            out.push_str(&format!(" + {}", term.fmt_mma(1)));
                        } else {
                            out.push_str(&format!(" + {}", term.fmt_mma(1)));
                        }
                    }
                    out
                }
            }
            Expr::Sub(a, b) => format!("{} - {}", a.fmt_mma(1), b.fmt_mma(2)),
            Expr::Mul(v) => {
                if v.is_empty() {
                    "1".to_string()
                } else {
                    v.iter().map(|f| f.fmt_mma(2)).collect::<Vec<_>>().join("*")
                }
            }
            Expr::Div(a, b) => format!("{}/{}", a.fmt_mma(2), b.fmt_mma(3)),
            Expr::Pow(a, b) => format!("{}^{}", a.fmt_mma(5), b.fmt_mma(4)),
            Expr::Exp(a) => format!("Exp[{}]", a.fmt_mma(0)),
            Expr::Ln(a) => format!("Log[{}]", a.fmt_mma(0)),
            Expr::Sin(a) => format!("Sin[{}]", a.fmt_mma(0)),
            Expr::Cos(a) => format!("Cos[{}]", a.fmt_mma(0)),
            Expr::Tan(a) => format!("Tan[{}]", a.fmt_mma(0)),
            Expr::Sinh(a) => format!("Sinh[{}]", a.fmt_mma(0)),
            Expr::Cosh(a) => format!("Cosh[{}]", a.fmt_mma(0)),
            Expr::Tanh(a) => format!("Tanh[{}]", a.fmt_mma(0)),
            Expr::Asin(a) => format!("ArcSin[{}]", a.fmt_mma(0)),
            Expr::Acos(a) => format!("ArcCos[{}]", a.fmt_mma(0)),
            Expr::Atan(a) => format!("ArcTan[{}]", a.fmt_mma(0)),
            Expr::Sqrt(a) => format!("Sqrt[{}]", a.fmt_mma(0)),
            Expr::Eml(l, r) => format!("EML[{}, {}]", l.fmt_mma(0), r.fmt_mma(0)),
        };
        if p < parent_prec {
            format!("({})", s)
        } else {
            s
        }
    }
}

impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_sympy())
    }
}

#[allow(dead_code)]
pub fn parse_decimal_to_rat(int_part: &str, frac_part: &str, exp10: i32) -> Option<BigRat> {
    let combined = format!("{}{}", int_part, frac_part);
    let num = BigInt::parse_dec(&combined)?;
    let net_exp = exp10 - (frac_part.len() as i32);
    let ten = BigInt::from_i64(10);
    if net_exp >= 0 {
        Some(BigRat::new(&num * &ten.pow_u32(net_exp as u32), BigInt::one()))
    } else {
        Some(BigRat::new(num, ten.pow_u32((-net_exp) as u32)))
    }
}
