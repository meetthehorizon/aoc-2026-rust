#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frac {
    n: i64,
    d: i64,
}

impl Frac {
    pub fn new(mut n: i64, mut d: i64) -> Self {
        assert!(d != 0, "zero denominator");
        if d < 0 {
            n = -n;
            d = -d;
        }

        let g = gcd(n.saturating_abs(), d);
        n /= g;
        d /= g;

        Frac { n, d }
    }
}

impl std::ops::Add for Frac {
    type Output = Frac;
    fn add(self, rhs: Frac) -> Frac {
        Frac::new(self.n * rhs.d + rhs.n * self.d, self.d * rhs.d)
    }
}

impl std::ops::Sub for Frac {
    type Output = Frac;
    fn sub(self, rhs: Frac) -> Frac {
        Frac::new(self.n * rhs.d - rhs.n * self.d, self.d * rhs.d)
    }
}
impl std::ops::Mul for Frac {
    type Output = Frac;
    fn mul(self, rhs: Frac) -> Frac {
        Frac::new(self.n * rhs.n, self.d * rhs.d)
    }
}
impl std::ops::Div for Frac {
    type Output = Frac;
    fn div(self, rhs: Frac) -> Frac {
        Frac::new(self.n * rhs.d, self.d * rhs.n)
    }
}
impl std::ops::Neg for Frac {
    type Output = Frac;
    fn neg(self) -> Frac {
        Frac {
            n: -self.n,
            d: self.d,
        }
    }
}

impl PartialOrd for Frac {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let a = self.n * other.d;
        let b = other.n * self.d;
        Some(a.cmp(&b))
    }
}

impl std::fmt::Display for Frac {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.d == 1 {
            write!(f, "{}", self.n)
        } else {
            write!(f, "{}/{}", self.n, self.d)
        }
    }
}

impl From<i64> for Frac {
    fn from(value: i64) -> Self {
        Frac::new(value, 1)
    }
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduction_and_sign() {
        assert_eq!(Frac::new(2, 4), Frac::new(1, 2));
        assert_eq!(Frac::new(-2, 4), Frac::new(-1, 2));
        assert_eq!(Frac::new(2, -4), Frac::new(-1, 2));
        assert_eq!(Frac::new(0, 7), Frac::new(0, 1));
    }

    #[test]
    fn whole_numbers_collapse() {
        assert_eq!(Frac::new(6, 3), Frac::from(2));
        assert_eq!(Frac::new(-6, 2), Frac::from(-3));
    }

    #[test]
    fn add_sub() {
        assert_eq!(Frac::new(1, 2) + Frac::new(1, 3), Frac::new(5, 6));
        assert_eq!(Frac::new(1, 2) + Frac::new(1, 2), Frac::from(1));
        assert_eq!(Frac::new(1, 2) - Frac::new(1, 3), Frac::new(1, 6));
        assert_eq!(Frac::new(1, 3) - Frac::new(1, 2), Frac::new(-1, 6));
    }

    #[test]
    fn mul_div() {
        assert_eq!(Frac::new(2, 3) * Frac::new(3, 4), Frac::new(1, 2));
        assert_eq!(Frac::new(2, 3) * Frac::new(-3, 4), Frac::new(-1, 2));
        assert_eq!(Frac::new(1, 2) / Frac::new(1, 3), Frac::new(3, 2));
        assert_eq!(Frac::new(1, 2) / Frac::from(2), Frac::new(1, 4));
        assert_eq!(Frac::new(1, 2) / Frac::new(-1, 3), Frac::new(-3, 2));
    }

    #[test]
    fn neg_double_negates() {
        assert_eq!(-Frac::new(1, 2), Frac::new(-1, 2));
        assert_eq!(-Frac::new(-1, 2), Frac::new(1, 2));
    }

    #[test]
    fn ordering_across_signs_and_denominators() {
        assert!(Frac::new(1, 3) < Frac::new(1, 2));
        assert!(Frac::new(2, 3) > Frac::new(1, 2));
        assert!(Frac::new(-1, 2) < Frac::new(1, 3));
        assert!(Frac::new(-1, 2) < Frac::new(-1, 3));
    }

    #[test]
    fn display_formats() {
        assert_eq!(format!("{}", Frac::new(3, 2)), "3/2");
        assert_eq!(format!("{}", Frac::new(-1, 2)), "-1/2");
        assert_eq!(format!("{}", Frac::new(7, 1)), "7");
        assert_eq!(format!("{}", Frac::new(0, 7)), "0");
    }

    #[test]
    fn mixed_with_from() {
        assert_eq!(Frac::new(1, 2) + Frac::from(1), Frac::new(3, 2));
        assert_eq!(Frac::from(3) - Frac::new(1, 2), Frac::new(5, 2));
    }

    #[test]
    #[should_panic]
    fn zero_denominator_panics() {
        Frac::new(1, 0);
    }
}
