use std::ops::{AddAssign, DivAssign, Index, IndexMut, MulAssign, Neg};

#[derive(PartialEq, Debug, Copy, Clone)]
pub struct Vec3 {
    e: [f64; 3],
}

impl Vec3 {
    pub const fn new(e0: f64, e1: f64, e2: f64) -> Self {
        Self { e: [e0, e1, e2] }
    }

    pub const fn x(&self) -> f64 {
        self.e[0]
    }
    pub const fn y(&self) -> f64 {
        self.e[1]
    }
    pub const fn z(&self) -> f64 {
        self.e[2]
    }

    pub fn length_squared(&self) -> f64 {
        let x2 = self.e[0] * self.e[0];
        let y2 = self.e[1] * self.e[1];
        let z2 = self.e[2] * self.e[2];

        x2 + y2 + z2
    }

    pub fn length(&self) -> f64 {
        self.length_squared().sqrt()
    }
}

impl Default for Vec3 {
    fn default() -> Self {
        Self { e: [0.0, 0.0, 0.0] }
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, rhs: Self) {
        self.e[0] += rhs.e[0];
        self.e[1] += rhs.e[1];
        self.e[2] += rhs.e[2];
    }
}

impl Neg for Vec3 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.e[0], -self.e[1], -self.e[2])
    }
}

impl MulAssign<f64> for Vec3 {
    fn mul_assign(&mut self, rhs: f64) {
        self.e[0] *= rhs;
        self.e[1] *= rhs;
        self.e[2] *= rhs;
    }
}

impl DivAssign<f64> for Vec3 {
    fn div_assign(&mut self, rhs: f64) {
        self.e[0] /= rhs;
        self.e[1] /= rhs;
        self.e[2] /= rhs;
    }
}

impl Index<usize> for Vec3 {
    type Output = f64;
    fn index(&self, index: usize) -> &Self::Output {
        &self.e[index]
    }
}

impl IndexMut<usize> for Vec3 {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.e[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length() {
        let l = Vec3::new(3.0, 4.0, 0.0);
        assert_eq!(l.length(), 5.0);
        assert_eq!(l.length_squared(), 25.0);
    }

    #[test]
    fn compound_ops() {
        let mut l = Vec3::new(1.0, 2.0, 3.0);
        l += Vec3::new(1.0, 1.0, 1.0);

        l *= 2.0;
        l /= 4.0;

        l[0] = 10.0;

        assert_eq!(l, Vec3::new(10.0, 1.5, 2.0));
        assert_eq!(-l, Vec3::new(-10.0, -1.5, -2.0));
    }
}
