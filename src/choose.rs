use std::ops::{Shl, Sub};

use factorial::Factorial;
use num_traits::{CheckedMul, CheckedSub, FromPrimitive, ToPrimitive, Unsigned};

pub trait Choose<Target = Self> {
    fn choose(&self, r: Target) -> Target;
}

impl<
        T: PartialOrd
            + Unsigned
            + CheckedMul
            + CheckedSub
            + Clone
            + FromPrimitive
            + ToPrimitive
            + Copy
            + Sub<Output = T>
            + Shl<u32, Output = T>,
    > Choose<T> for T
{
    fn choose(&self, r: T) -> T {
        self.factorial() / (r.factorial() * (self.sub(r)).factorial())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_2_choose_1() {
        assert_eq!((2 as u64).choose(1), 2)
    }

    #[test]
    fn test_5_choose_2() {
        assert_eq!((5 as u64).choose(2), 10)
    }
    #[test]
    fn test_6_choose_4() {
        assert_eq!((6 as u64).choose(4), 15)
    }
}
